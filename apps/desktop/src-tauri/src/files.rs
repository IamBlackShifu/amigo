use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::Manager;
use tauri_plugin_dialog::{DialogExt, FilePath};

const MAX_TEXT_BYTES: u64 = 5_000_000;
const MAX_PDF_BYTES: u64 = 20_000_000;
const PREVIEW_CHARS: usize = 4_000;
const MAX_IMPORTS: usize = 20;
static WRITE_LOCK: Mutex<()> = Mutex::new(());

type TextPreview = (String, u64, String, bool);
type StoredFile = (String, String);

#[derive(Clone)]
pub struct PdfWorker {
    pub python: PathBuf,
    pub script: PathBuf,
}

impl PdfWorker {
    fn preview(&self, bytes: &[u8]) -> Result<String, &'static str> {
        self.run(bytes, "--preview", None)
    }

    fn run(&self, bytes: &[u8], mode: &str, query: Option<&str>) -> Result<String, &'static str> {
        let mut command = Command::new(&self.python);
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
            .arg("-I")
            .arg(&self.script)
            .arg(mode)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "pdf_worker_unavailable")?;
        let mut stdin = child.stdin.take().ok_or("pdf_worker_unavailable")?;
        let written = (|| {
            if let Some(query) = query {
                stdin.write_all(query.as_bytes())?;
                stdin.write_all(b"\n")?;
            }
            stdin.write_all(bytes)
        })();
        drop(stdin);
        let output = child
            .wait_with_output()
            .map_err(|_| "pdf_worker_unavailable")?;
        if written.is_err() {
            return Err("pdf_worker_unavailable");
        }
        if !output.status.success() {
            return Err(match output.stdout.as_slice() {
                b"pdf_timeout" => "pdf_timeout",
                b"pdf_encrypted" => "pdf_encrypted",
                b"pdf_no_text" => "pdf_no_text",
                b"pdf_too_many_pages" => "pdf_too_many_pages",
                b"pdf_text_too_large" => "pdf_text_too_large",
                b"invalid_pdf" => "invalid_pdf",
                b"invalid_search" => "invalid_search",
                b"invalid_text_file" => "invalid_text_file",
                _ => "pdf_worker_unavailable",
            });
        }
        String::from_utf8(output.stdout).map_err(|_| "invalid_pdf")
    }
}

fn read_bytes(path: &Path, allow_pdf: bool) -> Result<(Vec<u8>, bool), &'static str> {
    #[cfg(windows)]
    if !matches!(
        path.components().next(),
        Some(std::path::Component::Prefix(prefix))
            if matches!(prefix.kind(), std::path::Prefix::Disk(_))
    ) {
        return Err("unsupported_file_location");
    }
    let extension = path.extension().and_then(|extension| extension.to_str());
    let (limit, is_pdf) = match extension.map(str::to_ascii_lowercase).as_deref() {
        Some("txt") => (MAX_TEXT_BYTES, false),
        Some("pdf") if allow_pdf => (MAX_PDF_BYTES, true),
        _ => return Err("unsupported_file_type"),
    };
    let metadata = fs::symlink_metadata(path).map_err(|_| "file_unavailable")?;
    if !metadata.is_file() {
        return Err("unsupported_file_type");
    }
    if metadata.len() > limit {
        return Err("file_too_large");
    }
    let file = File::open(path).map_err(|_| "file_unavailable")?;
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "file_unavailable")?;
    if bytes.len() as u64 > limit {
        return Err("file_too_large");
    }
    Ok((bytes, is_pdf))
}

fn read_document(
    path: &Path,
    pdf: Option<&PdfWorker>,
) -> Result<(Vec<u8>, TextPreview), &'static str> {
    let (bytes, is_pdf) = read_bytes(path, pdf.is_some())?;
    let size = bytes.len() as u64;
    let extracted;
    let text: &str = if let Some(worker) = pdf.filter(|_| is_pdf) {
        extracted = worker.preview(&bytes)?;
        &extracted
    } else {
        decode_text(&bytes)?
    };
    let mut chars = text.chars();
    let preview = chars.by_ref().take(PREVIEW_CHARS).collect();
    let info = (
        path.file_name()
            .ok_or("file_unavailable")?
            .to_string_lossy()
            .into_owned(),
        size,
        preview,
        chars.next().is_some(),
    );
    Ok((bytes, info))
}

fn decode_text(bytes: &[u8]) -> Result<&str, &'static str> {
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid_text_file")?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.trim().is_empty()
        || text
            .chars()
            .any(|character| character.is_control() && !matches!(character, '\t' | '\r' | '\n'))
    {
        return Err("invalid_text_file");
    }
    Ok(text)
}

fn library(app: &tauri::AppHandle) -> Result<PathBuf, &'static str> {
    Ok(app
        .path()
        .app_local_data_dir()
        .map_err(|_| "library_unavailable")?
        .join("development-text-library"))
}

fn entries(root: &Path) -> Result<Vec<(StoredFile, PathBuf)>, &'static str> {
    match fs::symlink_metadata(root) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Ok(metadata) if metadata.is_dir() => {}
        _ => return Err("library_unavailable"),
    }
    let mut results: Vec<(StoredFile, PathBuf)> = Vec::new();
    for entry in fs::read_dir(root).map_err(|_| "library_unavailable")? {
        let entry = entry.map_err(|_| "library_unavailable")?;
        let name = entry.file_name();
        let Some((id, label)) = name.to_str().and_then(|name| name.split_once('_')) else {
            continue;
        };
        if valid_id(id) && entry.file_type().is_ok_and(|kind| kind.is_file()) {
            results.push(((id.into(), label.into()), entry.path()));
        }
    }
    results.sort_unstable_by(|((left, _), _), ((right, _), _)| right.cmp(left));
    Ok(results)
}

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn save_copy(root: &Path, name: &str, bytes: &[u8]) -> Result<StoredFile, &'static str> {
    if Path::new(name).file_name().and_then(|value| value.to_str()) != Some(name) {
        return Err("file_unavailable");
    }
    let _guard = WRITE_LOCK.lock().map_err(|_| "library_unavailable")?;
    if entries(root)?.len() >= MAX_IMPORTS {
        return Err("library_full");
    }
    fs::create_dir_all(root).map_err(|_| "library_unavailable")?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "library_unavailable")?
        .as_nanos();
    let id = format!("{:032x}", (nonce << 32) | u128::from(std::process::id()));
    let staging = root.join(format!("{id}.partial"));
    let final_path = root.join(format!("{id}_{name}"));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staging)
        .map_err(|_| "library_unavailable")?;
    let written = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    if written
        .and_then(|_| fs::rename(&staging, final_path))
        .is_err()
    {
        let _ = fs::remove_file(&staging);
        return Err("library_unavailable");
    }
    Ok((id, name.into()))
}

fn open_copy(root: &Path, id: &str, pdf: Option<&PdfWorker>) -> Result<TextPreview, &'static str> {
    let ((_, label), path) = stored_file(root, id)?;
    let (_, (_, size, preview, truncated)) = read_document(&path, pdf)?;
    Ok((label, size, preview, truncated))
}

fn stored_file(root: &Path, id: &str) -> Result<(StoredFile, PathBuf), &'static str> {
    if !valid_id(id) {
        return Err("file_unavailable");
    }
    entries(root)?
        .into_iter()
        .find(|((stored_id, _), _)| stored_id == id)
        .ok_or("file_unavailable")
}

fn delete_copy(root: &Path, id: &str) -> Result<bool, &'static str> {
    if !valid_id(id) {
        return Err("file_unavailable");
    }
    let _guard = WRITE_LOCK.lock().map_err(|_| "library_unavailable")?;
    let Some((_, path)) = entries(root)?
        .into_iter()
        .find(|((stored_id, _), _)| stored_id == id)
    else {
        return Ok(false);
    };
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err("file_delete_failed"),
    }
}

#[tauri::command]
pub async fn delete_file(app: tauri::AppHandle, id: String) -> Result<bool, &'static str> {
    let root = library(&app)?;
    tauri::async_runtime::spawn_blocking(move || delete_copy(&root, &id))
        .await
        .map_err(|_| "library_unavailable")?
}

#[tauri::command]
pub async fn search_file(
    app: tauri::AppHandle,
    worker: tauri::State<'_, PdfWorker>,
    id: String,
    query: String,
    question: Option<bool>,
) -> Result<String, &'static str> {
    if query.trim().is_empty() || query.chars().count() > 160 || query.chars().any(char::is_control)
    {
        return Err("invalid_search");
    }
    let root = library(&app)?;
    let worker = worker.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (_, path) = stored_file(&root, &id)?;
        let (bytes, is_pdf) = read_bytes(&path, true)?;
        if !is_pdf {
            decode_text(&bytes)?;
        }
        let mode = match (question.unwrap_or_default(), is_pdf) {
            (true, true) => "--ask-pdf",
            (true, false) => "--ask-text",
            (false, true) => "--search-pdf",
            (false, false) => "--search-text",
        };
        worker.run(&bytes, mode, Some(&query))
    })
    .await
    .map_err(|_| "library_unavailable")?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    #[ignore = "requires the repository Python virtual environment with pypdf"]
    fn native_pdf_worker_rejects_corrupt_bytes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let worker = PdfWorker {
            python: root.join(if cfg!(windows) {
                ".venv/Scripts/python.exe"
            } else {
                ".venv/bin/python"
            }),
            script: root.join("services/intelligence/amigo/pdf.py"),
        };
        assert_eq!(worker.preview(b"%PDF-1.7"), Err("invalid_pdf"));
    }

    #[test]
    fn previews_only_bounded_utf8_text() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("amigo-text-{}-{nonce}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("fixture.TXT");
        fs::write(&path, format!("\u{feff}{}", "é".repeat(PREVIEW_CHARS + 1))).unwrap();
        let valid = read_document(&path, None).map(|(_, preview)| preview);
        fs::write(&path, [0xff]).unwrap();
        let malformed = read_document(&path, None);
        fs::write(&path, b"text\0binary").unwrap();
        let binary = read_document(&path, None);
        File::create(&path)
            .unwrap()
            .set_len(MAX_TEXT_BYTES + 1)
            .unwrap();
        let oversized = read_document(&path, None);
        let unsupported = read_document(&directory.join("fixture.exe"), None);
        fs::remove_file(&path).unwrap();
        fs::remove_dir(&directory).unwrap();

        assert_eq!(
            valid,
            Ok(("fixture.TXT".into(), 8005, "é".repeat(PREVIEW_CHARS), true))
        );
        assert_eq!(malformed, Err("invalid_text_file"));
        assert_eq!(binary, Err("invalid_text_file"));
        assert_eq!(oversized, Err("file_too_large"));
        assert_eq!(unsupported, Err("unsupported_file_type"));
    }

    #[test]
    fn managed_copy_reopens_independently_of_original() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("amigo-copy-{}-{nonce}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let original = directory.join("synthetic.txt");
        fs::write(&original, "Synthetic original").unwrap();
        let root = directory.join("library");
        let (bytes, preview) = read_document(&original, None).unwrap();
        let saved = save_copy(&root, &preview.0, &bytes).unwrap();
        assert_eq!(fs::read(&original).unwrap(), bytes);
        fs::write(&original, "Original changed").unwrap();
        assert_eq!(open_copy(&root, &saved.0, None), Ok(preview));
        assert_eq!(
            open_copy(&root, "../synthetic.txt", None),
            Err("file_unavailable")
        );
        let listed = entries(&root).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].0, saved);
        assert_eq!(
            delete_copy(&root, "../synthetic.txt"),
            Err("file_unavailable")
        );
        assert_eq!(delete_copy(&root, &saved.0), Ok(true));
        assert_eq!(delete_copy(&root, &saved.0), Ok(false));
        assert_eq!(open_copy(&root, &saved.0, None), Err("file_unavailable"));
        assert!(entries(&root).unwrap().is_empty());
        assert_eq!(fs::read_to_string(&original).unwrap(), "Original changed");
        fs::remove_file(original).unwrap();
        fs::remove_dir(root).unwrap();
        fs::remove_dir(directory).unwrap();
    }
}

#[tauri::command]
pub async fn import_file(
    app: tauri::AppHandle,
    worker: tauri::State<'_, PdfWorker>,
) -> Result<Option<StoredFile>, &'static str> {
    let root = library(&app)?;
    let worker = worker.inner().clone();
    let window = app
        .get_webview_window("main")
        .ok_or("file_picker_unavailable")?;
    tauri::async_runtime::spawn_blocking(move || {
        match window
            .dialog()
            .file()
            .set_parent(&window)
            .set_title("Choose a text or PDF file")
            .add_filter("Text and PDF", &["txt", "pdf"])
            .blocking_pick_file()
        {
            Some(FilePath::Path(path)) => {
                let (bytes, preview) = read_document(&path, Some(&worker))?;
                save_copy(&root, &preview.0, &bytes).map(Some)
            }
            Some(FilePath::Url(_)) => Err("unsupported_file_location"),
            None => Ok(None),
        }
    })
    .await
    .map_err(|_| "file_picker_unavailable")?
}

#[tauri::command]
pub async fn list_files(app: tauri::AppHandle) -> Result<Vec<StoredFile>, &'static str> {
    let root = library(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        Ok(entries(&root)?.into_iter().map(|(item, _)| item).collect())
    })
    .await
    .map_err(|_| "library_unavailable")?
}

#[tauri::command]
pub async fn open_file(
    app: tauri::AppHandle,
    id: String,
    worker: tauri::State<'_, PdfWorker>,
) -> Result<TextPreview, &'static str> {
    let root = library(&app)?;
    let worker = worker.inner().clone();
    tauri::async_runtime::spawn_blocking(move || open_copy(&root, &id, Some(&worker)))
        .await
        .map_err(|_| "library_unavailable")?
}
