#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chat_runtime::{
    chat_v2::LocalChatRequestV2,
    policy::{ChatRequest, LocalProposalV2, Proposal},
    ChatEvent, Runtime,
};
use tauri::{ipc::Channel, Manager, State};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
};

fn explicitly_approved(result: MessageDialogResult) -> bool {
    matches!(result, MessageDialogResult::Custom(label) if label == "Send")
}

#[tauri::command]
fn prepare_chat(
    request: ChatRequest,
    runtime: State<'_, Runtime>,
) -> Result<Proposal, &'static str> {
    runtime.prepare(request)
}
#[tauri::command]
async fn run_chat(
    app: tauri::AppHandle,
    id: String,
    on_event: Channel<ChatEvent>,
    runtime: State<'_, Runtime>,
) -> Result<(), &'static str> {
    if let Some(message) = runtime.confirmation_message(&id)? {
        let parent = app
            .get_webview_window("main")
            .ok_or("confirmation_unavailable")?;
        let approved = tauri::async_runtime::spawn_blocking(move || {
            let result = parent
                .dialog()
                .message(message)
                .title("AMIGO · Confirm cloud request")
                .buttons(MessageDialogButtons::YesNoCancelCustom(
                    "Deny".into(),
                    "Send".into(),
                    "Cancel".into(),
                ))
                .kind(MessageDialogKind::Warning)
                .blocking_show_with_result();
            explicitly_approved(result)
        })
        .await
        .map_err(|_| "confirmation_unavailable")?;
        if !approved {
            runtime.deny(&id)?;
            on_event
                .send(ChatEvent {
                    request_id: id,
                    kind: "denied",
                    text: String::new(),
                    code: None,
                })
                .map_err(|_| "view_disconnected")?;
            return Ok(());
        }
    }
    runtime
        .run(id, |event| {
            on_event.send(event).map_err(|_| "view_disconnected")
        })
        .await
}
#[tauri::command]
fn prepare_chat_v2(
    request: LocalChatRequestV2,
    runtime: State<'_, Runtime>,
) -> Result<LocalProposalV2, &'static str> {
    runtime.prepare_v2(request)
}

#[tauri::command]
async fn run_chat_v2(
    id: String,
    on_event: Channel<ChatEvent>,
    runtime: State<'_, Runtime>,
) -> Result<(), &'static str> {
    runtime
        .run_v2(id, |event| {
            on_event.send(event).map_err(|_| "view_disconnected")
        })
        .await
}

#[tauri::command]
fn cancel_chat(id: String, runtime: State<'_, Runtime>) -> Result<(), &'static str> {
    runtime.cancel(&id)
}
#[tauri::command]
fn set_offline(value: bool, runtime: State<'_, Runtime>) -> Result<(), &'static str> {
    runtime.set_offline(value)
}
#[tauri::command]
async fn save_api_key(secret: String) -> Result<(), &'static str> {
    tauri::async_runtime::spawn_blocking(move || chat_runtime::vault::save(secret))
        .await
        .map_err(|_| "vault_unavailable")?
}
#[tauri::command]
async fn delete_api_key() -> Result<(), &'static str> {
    tauri::async_runtime::spawn_blocking(chat_runtime::vault::remove)
        .await
        .map_err(|_| "vault_unavailable")?
}

mod files;
mod memory;

fn main() {
    // Development-only worker location; packaged sidecars are a G4 deliverable.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let python = root.join(if cfg!(windows) {
        ".venv/Scripts/python.exe"
    } else {
        ".venv/bin/python"
    });
    let worker = root.join("services/intelligence/worker.py");
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(files::PdfWorker {
            python: python.clone(),
            script: root.join("services/intelligence/amigo/pdf.py"),
        })
        .manage(memory::MemoryWorker::new(
            python.clone(),
            root.join("services/intelligence/memory_worker.py"),
        ))
        .manage(Runtime::new(python, worker))
        .invoke_handler(tauri::generate_handler![
            prepare_chat,
            run_chat,
            prepare_chat_v2,
            run_chat_v2,
            cancel_chat,
            set_offline,
            save_api_key,
            delete_api_key,
            memory::memory_request,
            files::import_file,
            files::list_files,
            files::open_file,
            files::search_file,
            files::delete_file
        ])
        .build(tauri::generate_context!())
        .expect("desktop runtime failed");
    app.run(|handle, event| {
        if matches!(
            event,
            tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
        ) {
            handle.state::<Runtime>().shutdown();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_webview_rejects_cloud_v2_requests_and_mismatched_tickets() {
        let app = tauri::test::mock_builder()
            .manage(Runtime::new(Default::default(), Default::default()))
            .invoke_handler(tauri::generate_handler![prepare_chat_v2, run_chat_v2])
            .build(tauri::generate_context!())
            .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let invoke = |command: &str, body: &str| {
            tauri::test::get_ipc_response(
                &webview,
                tauri::webview::InvokeRequest {
                    cmd: command.into(),
                    callback: tauri::ipc::CallbackFn(0),
                    error: tauri::ipc::CallbackFn(1),
                    url: if cfg!(windows) {
                        "http://tauri.localhost"
                    } else {
                        "tauri://localhost"
                    }
                    .parse()
                    .unwrap(),
                    body: tauri::ipc::InvokeBody::Json(body.parse().unwrap()),
                    headers: Default::default(),
                    invoke_key: tauri::test::INVOKE_KEY.into(),
                },
            )
        };
        let prepare = |provider: &str| {
            let body = format!(
                r#"{{"request":{{"schema_version":2,"provider":"{provider}","model":"synthetic","messages":[{{"role":"user","content":"Synthetic"}}]}}}}"#
            );
            invoke("prepare_chat_v2", &body)
        };
        assert!(prepare("ollama").is_ok());
        assert_eq!(
            prepare("openai").err().unwrap(),
            "invalid_local_chat_contract"
        );
        assert_eq!(
            invoke(
                "run_chat_v2",
                r#"{"id":"unissued-ticket","onEvent":"__CHANNEL__:2"}"#,
            )
            .err()
            .unwrap(),
            "approval_mismatch"
        );
    }

    #[test]
    fn only_explicit_send_grants_cloud_consent() {
        assert!(explicitly_approved(MessageDialogResult::Custom(
            "Send".into()
        )));
        for result in [
            MessageDialogResult::Ok,
            MessageDialogResult::Yes,
            MessageDialogResult::No,
            MessageDialogResult::Cancel,
            MessageDialogResult::Custom("Deny".into()),
            MessageDialogResult::Custom("Cancel".into()),
        ] {
            assert!(!explicitly_approved(result));
        }
    }
}
