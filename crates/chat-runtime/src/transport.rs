use crate::chat_v2::{ollama_body, LocalChatRequestV2};
use crate::policy::{ChatRequest, Provider, OUTPUT_TOKENS};
use serde_json::{json, Value};

pub const MAX_LINE: usize = 16_384;
pub const MAX_WIRE: usize = 1_048_576;
pub const MAX_OUTPUT: usize = 65_536;

/// Parse only display text. Tool calls are never interpreted as actions.
pub fn parse_line(provider: Provider, line: &str) -> Result<(String, bool), &'static str> {
    if line.len() > MAX_LINE {
        return Err("provider_frame_too_large");
    }
    let data = if provider == Provider::Openai {
        if !line.starts_with("data:") {
            return Ok((String::new(), false));
        }
        line[5..].trim()
    } else {
        line.trim()
    };
    if data.is_empty() {
        return Ok((String::new(), false));
    }
    if provider == Provider::Openai && data == "[DONE]" {
        return Ok((String::new(), true));
    }
    let value: Value = serde_json::from_str(data).map_err(|_| "invalid_provider_response")?;
    if value.get("error").is_some() {
        return Err("provider_error");
    }
    let text = match provider {
        Provider::Ollama => value.pointer("/message/content"),
        Provider::Openai => value.pointer("/choices/0/delta/content"),
        Provider::Demo => return Err("invalid_provider"),
    };
    let text = match text {
        None | Some(Value::Null) => "",
        Some(Value::String(text)) => text.as_str(),
        _ => return Err("invalid_provider_response"),
    };
    Ok((
        text.to_owned(),
        provider == Provider::Ollama && value["done"] == true,
    ))
}

pub async fn stream<F>(request: &ChatRequest, emit: &mut F) -> Result<(), &'static str>
where
    F: FnMut(String) -> Result<(), &'static str> + Send,
{
    let client = provider_client()?;
    let body = if request.provider == Provider::Ollama {
        json!({"model": request.model, "messages": [{"role":"user","content":request.prompt}],
            "stream":true, "options":{"num_predict": OUTPUT_TOKENS}})
    } else {
        json!({"model": request.model, "messages": [{"role":"user","content":request.prompt}],
            "stream":true, "max_completion_tokens": OUTPUT_TOKENS, "store":false})
    };
    let mut builder = client.post(request.destination()).json(&body);
    if request.provider == Provider::Openai {
        let key = tokio::task::spawn_blocking(crate::vault::load)
            .await
            .map_err(|_| "vault_unavailable")??;
        builder = builder.bearer_auth(key);
    }
    let response = builder.send().await.map_err(|_| "provider_unreachable")?;
    consume(request.provider, response, emit).await
}

fn provider_client() -> Result<reqwest::Client, &'static str> {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|_| "transport_unavailable")
}

pub async fn stream_local_v2<F>(
    request: &LocalChatRequestV2,
    emit: &mut F,
) -> Result<(), &'static str>
where
    F: FnMut(String) -> Result<(), &'static str> + Send,
{
    stream_local_v2_at(request, "http://127.0.0.1:11434/api/chat", emit).await
}

pub(super) async fn stream_local_v2_at<F>(
    request: &LocalChatRequestV2,
    endpoint: &str,
    emit: &mut F,
) -> Result<(), &'static str>
where
    F: FnMut(String) -> Result<(), &'static str> + Send,
{
    let body = ollama_body(request)?;
    let client = provider_client()?;
    let response = client
        .post(endpoint)
        .json(&body)
        .send()
        .await
        .map_err(|_| "provider_unreachable")?;
    consume(Provider::Ollama, response, emit).await
}

async fn consume<F>(
    provider: Provider,
    mut response: reqwest::Response,
    emit: &mut F,
) -> Result<(), &'static str>
where
    F: FnMut(String) -> Result<(), &'static str> + Send,
{
    if !response.status().is_success() {
        return Err("provider_rejected_request");
    }
    let mut wire = 0;
    let mut output = 0;
    let mut buffer = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "provider_stream_failed")?
    {
        wire += chunk.len();
        if wire > MAX_WIRE {
            return Err("provider_response_too_large");
        }
        buffer.extend_from_slice(&chunk);
        while let Some(end) = buffer.iter().position(|b| *b == b'\n') {
            if end > MAX_LINE {
                return Err("provider_frame_too_large");
            }
            let line =
                std::str::from_utf8(&buffer[..end]).map_err(|_| "invalid_provider_response")?;
            let (text, done) = parse_line(provider, line)?;
            output += text.len();
            if output > MAX_OUTPUT {
                return Err("provider_output_too_large");
            }
            if !text.is_empty() {
                emit(text)?;
            }
            buffer.drain(..=end);
            if done {
                return Ok(());
            }
        }
        if buffer.len() > MAX_LINE {
            return Err("provider_frame_too_large");
        }
    }
    // Never label a truncated stream completed.
    Err("provider_stream_incomplete")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_text_and_terminal_without_tools() {
        assert_eq!(
            parse_line(
                Provider::Ollama,
                r#"{"message":{"content":"Hi"},"done":false}"#
            )
            .unwrap(),
            ("Hi".into(), false)
        );
        assert_eq!(
            parse_line(Provider::Openai, "data: [DONE]").unwrap(),
            ("".into(), true)
        );
        assert_eq!(
            parse_line(
                Provider::Openai,
                r#"data: {"choices":[{"delta":{"content":"Hi","tool_calls":[{"name":"shell"}]}}]}"#
            )
            .unwrap(),
            ("Hi".into(), false)
        );
        assert!(parse_line(Provider::Ollama, "{broken").is_err());
        assert!(parse_line(Provider::Openai, &"x".repeat(MAX_LINE + 1)).is_err());
    }

    #[tokio::test]
    async fn structured_request_round_trips_through_loopback_fixture() {
        use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
        let request: LocalChatRequestV2 = serde_json::from_value(json!({
            "schema_version": 2, "provider": "ollama", "model": "synthetic",
            "messages": [
                {"role":"user","content":"First"},
                {"role":"assistant","content":"Reply"},
                {"role":"user","content":"Next"}
            ]
        }))
        .unwrap();
        let expected = ollama_body(&request).unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}/api/chat", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let (socket, _) = listener.accept().await.unwrap();
            let mut socket = BufReader::new(socket);
            let mut line = String::new();
            socket.read_line(&mut line).await.unwrap();
            assert_eq!(line.trim_end(), "POST /api/chat HTTP/1.1");
            let mut size = None;
            loop {
                line.clear();
                assert!(socket.read_line(&mut line).await.unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
                let (name, value) = line.split_once(':').unwrap();
                assert!(!name.eq_ignore_ascii_case("authorization"));
                if name.eq_ignore_ascii_case("content-length") {
                    size = Some(value.trim().parse::<usize>().unwrap());
                }
            }
            let mut bytes = vec![0; size.unwrap()];
            socket.read_exact(&mut bytes).await.unwrap();
            assert_eq!(serde_json::from_slice::<Value>(&bytes).unwrap(), expected);
            let body =
                "{\"message\":{\"content\":\"Synthetic\"},\"done\":false}\n{\"done\":true}\n";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            socket
                .get_mut()
                .write_all(response.as_bytes())
                .await
                .unwrap();
        });
        let mut output = Vec::new();
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            stream_local_v2_at(&request, &endpoint, &mut |text| {
                output.push(text);
                Ok(())
            }),
        )
        .await
        .unwrap();
        server.await.unwrap();
        assert_eq!(result, Ok(()));
        assert_eq!(output, ["Synthetic"]);
    }

    #[tokio::test]
    async fn local_fixture_stream_and_incomplete_stream() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        for (body, expected) in [
            (
                "{\"message\":{\"content\":\"Synthetic\"},\"done\":false}\n{\"done\":true}\n",
                true,
            ),
            (
                "{\"message\":{\"content\":\"Partial\"},\"done\":false}\n",
                false,
            ),
        ] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            let server = tokio::spawn(async move {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut input = [0u8; 1024];
                let _ = socket.read(&mut input).await;
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                socket.write_all(reply.as_bytes()).await.unwrap();
            });
            let client = reqwest::Client::builder().no_proxy().build().unwrap();
            let response = client.get(format!("http://{addr}")).send().await.unwrap();
            let mut parts = Vec::new();
            let result = consume(Provider::Ollama, response, &mut |part| {
                parts.push(part);
                Ok(())
            })
            .await;
            assert_eq!(result.is_ok(), expected);
            assert_eq!(parts.len(), 1);
            server.await.unwrap();
        }
    }
}
