pub mod chat_v2;
pub mod policy;
mod transport;
pub mod vault;

use chat_v2::LocalChatRequestV2;
use policy::{ChatRequest, LocalProposalV2, Proposal, Provider, Session};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, process::Stdio, sync::Mutex, time::Duration};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

#[derive(Clone, Serialize)]
pub struct ChatEvent {
    pub request_id: String,
    pub kind: &'static str,
    pub text: String,
    pub code: Option<&'static str>,
}

enum RunRequest {
    Single(ChatRequest),
    LocalV2(LocalChatRequestV2),
}

pub struct Runtime {
    session: Mutex<Session>,
    python: PathBuf,
    worker: PathBuf,
    #[cfg(test)]
    local_v2_test_endpoint: Option<String>,
}

struct ActiveRequest<'a> {
    session: &'a Mutex<Session>,
    id: &'a str,
}

impl Drop for ActiveRequest<'_> {
    fn drop(&mut self) {
        if let Ok(mut session) = self.session.lock() {
            if session.active.as_ref().is_some_and(|(id, _)| id == self.id) {
                session.active = None;
            }
        }
    }
}

impl Runtime {
    pub fn new(python: PathBuf, worker: PathBuf) -> Self {
        Self {
            session: Mutex::new(Session::default()),
            python,
            worker,
            #[cfg(test)]
            local_v2_test_endpoint: None,
        }
    }

    pub fn prepare(&self, request: ChatRequest) -> Result<Proposal, &'static str> {
        let provider = request.provider;
        let mut session = self.session.lock().map_err(|_| "state_unavailable")?;
        let result = session.prepare(request);
        if let Err(code) = result {
            session.record(None, provider, "denied", Some(code));
        }
        result
    }
    pub fn prepare_v2(&self, request: LocalChatRequestV2) -> Result<LocalProposalV2, &'static str> {
        let mut session = self.session.lock().map_err(|_| "state_unavailable")?;
        let result = session.prepare_v2(request);
        if let Err(code) = result {
            session.record(None, Provider::Ollama, "denied", Some(code));
        }
        result
    }

    pub fn confirmation_message(&self, id: &str) -> Result<Option<String>, &'static str> {
        self.session
            .lock()
            .map_err(|_| "state_unavailable")?
            .confirmation_message(id)
    }
    pub fn deny(&self, id: &str) -> Result<(), &'static str> {
        self.session
            .lock()
            .map_err(|_| "state_unavailable")?
            .deny(id);
        Ok(())
    }
    pub fn cancel(&self, id: &str) -> Result<(), &'static str> {
        self.session
            .lock()
            .map_err(|_| "state_unavailable")?
            .cancel(id)
    }
    pub fn set_offline(&self, value: bool) -> Result<(), &'static str> {
        self.session
            .lock()
            .map_err(|_| "state_unavailable")?
            .set_offline(value);
        Ok(())
    }
    pub fn shutdown(&self) {
        let _ = self.set_offline(true);
    }

    pub async fn run<F>(&self, id: String, mut send: F) -> Result<(), &'static str>
    where
        F: FnMut(ChatEvent) -> Result<(), &'static str> + Send,
    {
        self.run_request(id, false, &mut send).await
    }

    pub async fn run_v2<F>(&self, id: String, mut send: F) -> Result<(), &'static str>
    where
        F: FnMut(ChatEvent) -> Result<(), &'static str> + Send,
    {
        self.run_request(id, true, &mut send).await
    }

    async fn run_request<F>(
        &self,
        id: String,
        local_v2: bool,
        send: &mut F,
    ) -> Result<(), &'static str>
    where
        F: FnMut(ChatEvent) -> Result<(), &'static str> + Send,
    {
        let (request, mut cancel) = {
            let mut session = self.session.lock().map_err(|_| "state_unavailable")?;
            if local_v2 {
                let (request, cancel) = session.begin_v2(&id)?;
                (RunRequest::LocalV2(request), cancel)
            } else {
                let (request, cancel) = session.begin(&id)?;
                (RunRequest::Single(request), cancel)
            }
        };
        let active = ActiveRequest {
            session: &self.session,
            id: &id,
        };
        let provider = match &request {
            RunRequest::Single(request) => request.provider,
            RunRequest::LocalV2(_) => Provider::Ollama,
        };
        let mut emit = |text| {
            send(ChatEvent {
                request_id: id.clone(),
                kind: "delta",
                text,
                code: None,
            })
        };
        let result = tokio::select! {
            biased;
            _ = cancel.changed() => Err("cancelled"),
            _ = tokio::time::sleep(Duration::from_secs(120)) => Err("request_timeout"),
            result = async {
                match request {
                    RunRequest::Single(request) if request.provider == Provider::Demo => {
                        self.demo(&id, &request, &mut emit).await
                    }
                    RunRequest::Single(request) => transport::stream(&request, &mut emit).await,
                    RunRequest::LocalV2(request) => {
                        #[cfg(test)]
                        if let Some(endpoint) = &self.local_v2_test_endpoint {
                            return transport::stream_local_v2_at(&request, endpoint, &mut emit).await;
                        }
                        transport::stream_local_v2(&request, &mut emit).await
                    }
                }
            } => result,
        };
        // Dropping the adapter future closes the HTTP body or kills the owned worker.
        drop(active);
        let (kind, code) = match result {
            Ok(()) => ("completed", None),
            Err("cancelled") => ("cancelled", None),
            Err(code) => ("failed", Some(code)),
        };
        self.session
            .lock()
            .map_err(|_| "state_unavailable")?
            .record(Some(id.clone()), provider, kind, code);
        send(ChatEvent {
            request_id: id,
            kind,
            text: String::new(),
            code,
        })
    }

    async fn demo<F>(
        &self,
        id: &str,
        request: &ChatRequest,
        emit: &mut F,
    ) -> Result<(), &'static str>
    where
        F: FnMut(String) -> Result<(), &'static str> + Send,
    {
        let mut command = tokio::process::Command::new(&self.python);
        command.env_clear();
        if let Some(value) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", value);
        }
        command
            .arg("-I")
            .arg("-u")
            .arg(&self.worker)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        #[cfg(windows)]
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
        let mut child = command.spawn().map_err(|_| "python_worker_unavailable")?;
        let input = serde_json::json!({"request_id":id,"provider":"demo","prompt":request.prompt});
        let mut stdin = child.stdin.take().ok_or("worker_pipe_failed")?;
        stdin
            .write_all(format!("{input}\n").as_bytes())
            .await
            .map_err(|_| "worker_pipe_failed")?;
        drop(stdin);
        let mut reader = BufReader::new(child.stdout.take().ok_or("worker_pipe_failed")?);
        let mut completed = false;
        let mut output = 0;
        loop {
            let mut line = String::new();
            let bytes = (&mut reader)
                .take(16_385)
                .read_line(&mut line)
                .await
                .map_err(|_| "worker_pipe_failed")?;
            if bytes == 0 {
                break;
            }
            if bytes > 16_384 || completed {
                return Err("invalid_worker_response");
            }
            let event: WorkerEvent =
                serde_json::from_str(&line).map_err(|_| "invalid_worker_response")?;
            if event.request_id != id || event.provider != "demo" {
                return Err("invalid_worker_response");
            }
            match event.kind.as_str() {
                "delta" => {
                    output += event.text.len();
                    if output > transport::MAX_OUTPUT {
                        return Err("worker_output_too_large");
                    }
                    emit(event.text)?;
                }
                "completed" if event.text.is_empty() => completed = true,
                _ => return Err("invalid_worker_response"),
            }
        }
        if !child.wait().await.map_err(|_| "worker_failed")?.success() || !completed {
            return Err("worker_failed");
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkerEvent {
    request_id: String,
    provider: String,
    #[serde(rename = "type")]
    kind: String,
    text: String,
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn local_v2_stream_cancels_after_first_delta() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}/api/chat", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let (socket, _) = listener.accept().await.unwrap();
            let mut socket = BufReader::new(socket);
            let mut line = String::new();
            let mut content_length = None;
            loop {
                line.clear();
                assert!(socket.read_line(&mut line).await.unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
                if let Some((name, value)) = line.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        content_length = Some(value.trim().parse::<usize>().unwrap());
                    }
                }
            }

            let mut request_body = vec![0; content_length.unwrap()];
            socket.read_exact(&mut request_body).await.unwrap();

            let chunk = "{\"message\":{\"content\":\"Synthetic\"},\"done\":false}\n";
            let response = format!(
                "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{chunk}\r\n",
                chunk.len()
            );
            socket
                .get_mut()
                .write_all(response.as_bytes())
                .await
                .unwrap();
            assert_eq!(socket.read(&mut [0]).await.unwrap(), 0);
        });

        let mut runtime = Runtime::new(PathBuf::new(), PathBuf::new());
        runtime.local_v2_test_endpoint = Some(endpoint);
        let request = LocalChatRequestV2 {
            schema_version: 2,
            provider: "ollama".into(),
            model: "synthetic".into(),
            messages: vec![chat_v2::Message {
                role: chat_v2::Role::User,
                content: "Synthetic".into(),
            }],
        };
        let proposal = runtime.prepare_v2(request.clone()).unwrap();
        let id = proposal.id;
        let mut events = Vec::new();
        let result = tokio::time::timeout(
            Duration::from_secs(5),
            runtime.run_v2(id.clone(), |event| {
                if event.kind == "delta" {
                    assert_eq!(event.text, "Synthetic");
                    runtime.cancel(&id).unwrap();
                }
                events.push(event.kind);
                Ok(())
            }),
        )
        .await;
        result.unwrap().unwrap();
        tokio::time::timeout(Duration::from_secs(5), server)
            .await
            .expect("cancelled stream must close its provider connection")
            .unwrap();
        assert_eq!(events, ["delta", "cancelled"]);
        assert!(runtime.prepare_v2(request).is_ok());
    }

    #[test]
    fn dropping_request_releases_shared_slot() {
        let runtime = Runtime::new(PathBuf::new(), PathBuf::new());
        let request = || ChatRequest {
            provider: Provider::Demo,
            model: String::new(),
            prompt: "Synthetic".into(),
        };
        let first = runtime.prepare(request()).unwrap();
        runtime.session.lock().unwrap().begin(&first.id).unwrap();
        let active = ActiveRequest {
            session: &runtime.session,
            id: &first.id,
        };
        assert!(matches!(runtime.prepare(request()), Err("busy")));
        drop(active);
        assert!(runtime.prepare(request()).is_ok());
    }

    #[tokio::test]
    async fn missing_worker_errors_without_fallback() {
        let runtime = Runtime::new(
            PathBuf::from("missing-amigo-python"),
            PathBuf::from("missing-worker"),
        );
        let proposal = runtime
            .prepare(ChatRequest {
                provider: Provider::Demo,
                model: String::new(),
                prompt: "Synthetic".into(),
            })
            .unwrap();
        let mut events = Vec::new();
        runtime
            .run(proposal.id, |event| {
                events.push(event);
                Ok(())
            })
            .await
            .unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].kind, "failed");
        assert_eq!(events[0].code, Some("python_worker_unavailable"));
        let session = runtime.session.lock().unwrap();
        let audit = serde_json::to_string(&session.audit).unwrap();
        assert!(audit.contains("python_worker_unavailable"));
        assert!(!audit.contains("Synthetic"));
    }

    #[tokio::test]
    async fn runtime_rejects_cross_version_tickets_before_dispatch() {
        let runtime = Runtime::new(PathBuf::new(), PathBuf::new());
        let v1 = runtime
            .prepare(ChatRequest {
                provider: Provider::Demo,
                model: String::new(),
                prompt: "Synthetic".into(),
            })
            .unwrap();
        assert_eq!(
            runtime
                .run_v2(v1.id, |_| panic!("wrong version emitted an event"))
                .await,
            Err("approval_missing")
        );

        let v2 = runtime
            .prepare_v2(LocalChatRequestV2 {
                schema_version: 2,
                provider: "ollama".into(),
                model: "synthetic".into(),
                messages: vec![chat_v2::Message {
                    role: chat_v2::Role::User,
                    content: "Synthetic".into(),
                }],
            })
            .unwrap();
        assert_eq!(
            runtime
                .run(v2.id.clone(), |_| panic!("wrong version emitted an event"))
                .await,
            Err("approval_missing")
        );
        let mut session = runtime.session.lock().unwrap();
        assert!(session.active.is_none());
        assert!(session.begin_v2(&v2.id).is_ok());
    }

    #[tokio::test]
    #[ignore = "requires the repository Python virtual environment"]
    async fn owned_python_worker_streams_and_cancels() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let python = root.join(if cfg!(windows) {
            ".venv/Scripts/python.exe"
        } else {
            ".venv/bin/python"
        });
        let runtime = Runtime::new(python, root.join("services/intelligence/worker.py"));
        let request = || ChatRequest {
            provider: Provider::Demo,
            model: String::new(),
            prompt: "Synthetic".into(),
        };
        let p = runtime.prepare(request()).unwrap();
        let mut events = Vec::new();
        runtime
            .run(p.id, |event| {
                events.push(event);
                Ok(())
            })
            .await
            .unwrap();
        assert_eq!(events.last().unwrap().kind, "completed");
        assert_eq!(
            events
                .iter()
                .map(|e| e.text.as_str())
                .collect::<String>()
                .trim(),
            "Demo response. No model or external service was contacted."
        );

        let p = runtime.prepare(request()).unwrap();
        let id = p.id.clone();
        let mut events = Vec::new();
        runtime
            .run(p.id, |event| {
                if event.kind == "delta" {
                    runtime.cancel(&id).unwrap();
                }
                events.push(event);
                Ok(())
            })
            .await
            .unwrap();
        assert_eq!(events.last().unwrap().kind, "cancelled");
        assert_eq!(events.iter().filter(|e| e.kind == "delta").count(), 1);

        let runtime = Runtime::new(
            runtime.python.clone(),
            root.join("fixtures/chat-paused-worker.py"),
        );
        let proposal = runtime.prepare(request()).unwrap();
        let (started, first_delta) = tokio::sync::oneshot::channel();
        let mut started = Some(started);
        let mut running = Box::pin(runtime.run(proposal.id, |event| {
            if event.kind == "delta" {
                if let Some(started) = started.take() {
                    let _ = started.send(());
                }
            }
            Ok(())
        }));
        tokio::select! {
            biased;
            result = first_delta => result.unwrap(),
            result = &mut running => panic!("request ended before drop could be tested: {result:?}"),
        }
        assert!(matches!(runtime.prepare(request()), Err("busy")));
        drop(running);
        assert!(runtime.prepare(request()).is_ok());
    }
}
