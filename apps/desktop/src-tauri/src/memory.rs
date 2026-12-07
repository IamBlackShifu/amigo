use std::{
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};
use tauri::Manager;

#[derive(Clone)]
pub struct MemoryWorker {
    python: PathBuf,
    script: PathBuf,
}

impl MemoryWorker {
    pub fn new(python: PathBuf, script: PathBuf) -> Self {
        Self { python, script }
    }
}

#[tauri::command]
pub async fn memory_request(
    app: tauri::AppHandle,
    worker: tauri::State<'_, MemoryWorker>,
    operation: String,
    fields: Vec<String>,
) -> Result<String, &'static str> {
    let limits: &[usize] = match operation.as_str() {
        "search" => &[256],
        "save" => &[4096, 256],
        "edit" => &[36, 4096, 256],
        "delete" => &[36],
        _ => return Err("invalid_memory_request"),
    };
    if fields.len() != limits.len()
        || fields.iter().zip(limits).any(|(field, limit)| {
            field.trim().is_empty() || field.contains('\0') || field.chars().count() > *limit
        })
    {
        return Err("invalid_memory_request");
    }
    let database = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "memory_unavailable")?
        .join("development-memory.sqlite");
    let worker = worker.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut command = Command::new(worker.python);
        command.env_clear();
        if let Some(value) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", value);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let mut child = command
            .arg("-E")
            .arg(worker.script)
            .arg(database)
            .arg(operation)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "memory_unavailable")?;
        let write_result = child
            .stdin
            .take()
            .ok_or("memory_unavailable")?
            .write_all(fields.join("\0").as_bytes());
        let output = child.wait_with_output().map_err(|_| "memory_unavailable")?;
        if write_result.is_err() || !output.status.success() {
            return Err("memory_request_failed");
        }
        String::from_utf8(output.stdout).map_err(|_| "memory_request_failed")
    })
    .await
    .map_err(|_| "memory_unavailable")?
}
