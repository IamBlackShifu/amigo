import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

type TextPreview = [name: string, bytes: number, text: string, truncated: boolean];
type StoredFile = [id: string, name: string];
type Evidence = { page: number | null; text: string };

const messages: Record<string, string> = {
  file_too_large: "Choose a text file up to 5 MB or a PDF up to 20 MB.",
  invalid_text_file: "Choose a non-empty UTF-8 text file.",
  unsupported_file_type: "Choose a regular .txt or .pdf file.",
  unsupported_file_location: "Choose a file from a supported local path.",
  library_full: "This development library has reached its 20-file limit.",
  invalid_pdf: "This PDF is invalid or exceeds parser limits.",
  pdf_encrypted: "Encrypted PDFs cannot be imported.",
  pdf_no_text: "This PDF has no extractable text.",
  pdf_timeout: "PDF parsing exceeded the time limit.",
  pdf_too_many_pages: "Choose a PDF with up to 200 pages.",
  pdf_text_too_large: "This PDF contains too much extracted text.",
  pdf_worker_unavailable: "The local PDF parser is unavailable.",
  invalid_search: "Enter a phrase of up to 160 characters.",
};

export function FilesPanel() {
  const [preview, setPreview] = useState<TextPreview | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [question, setQuestion] = useState(false);
  const [evidence, setEvidence] = useState<Evidence[]>([]);
  const [files, setFiles] = useState<StoredFile[]>([]);
  const [pendingDelete, setPendingDelete] = useState<StoredFile | null>(null);
  const [loading, setLoading] = useState(isTauri);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("");

  useEffect(() => {
    if (!isTauri()) return;
    let mounted = true;
    invoke<StoredFile[]>("list_files").then(
      items => {
        if (mounted) setFiles(current => [
          ...current,
          ...items.filter(([id]) => !current.some(([known]) => known === id)),
        ]);
      },
      () => { if (mounted) setStatus("The library could not be loaded."); },
    ).finally(() => { if (mounted) setLoading(false); });
    return () => { mounted = false; };
  }, []);

  async function chooseFile() {
    setBusy(true);
    setStatus("");
    try {
      const result = await invoke<StoredFile | null>("import_file");
      if (result) setFiles(items => [result, ...items.filter(([id]) => id !== result[0])]);
      setStatus(result ? "File imported." : "File selection canceled.");
    } catch (error) {
      setStatus(messages[String(error)] ?? "The file could not be opened.");
    } finally {
      setBusy(false);
    }
  }

  async function openFile(id: string) {
    setBusy(true);
    try {
      setPreview(await invoke<TextPreview>("open_file", { id }));
      setSelected(id);
      setQuery("");
      setEvidence([]);
      setStatus("Preview ready.");
    } catch (error) {
      setStatus(messages[String(error)] ?? "The managed copy could not be opened.");
    } finally {
      setBusy(false);
    }
  }

  async function search(event: React.SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selected || !query.trim() || busy) return;
    setBusy(true);
    setEvidence([]);
    setStatus("Searching this file.");
    try {
      const results: Evidence[] = JSON.parse(await invoke<string>("search_file", {
        id: selected, query, question,
      }));
      setEvidence(results);
      setStatus(results.length
        ? (question ? "Answer excerpts found." : "Matching excerpts found.")
        : "No matching evidence in this file.");
    } catch (error) {
      setStatus(messages[String(error)] ?? "This file could not be searched.");
    } finally {
      setBusy(false);
    }
  }

  async function deleteFile(id: string) {
    setBusy(true);
    try {
      const deleted = await invoke<boolean>("delete_file", { id });
      setFiles(items => items.filter(([fileId]) => fileId !== id));
      if (selected === id) {
        setSelected(null);
        setPreview(null);
        setEvidence([]);
        setQuery("");
      }
      setPendingDelete(null);
      setStatus(deleted ? "Managed copy deleted." : "This copy is already absent.");
    } catch {
      setStatus("The managed copy could not be deleted. Try again or cancel.");
    } finally {
      setBusy(false);
    }
  }

  const libraryLocked = busy || loading || pendingDelete !== null;

  return <section>
    <h1>A library you choose.</h1>
    <p className="lead">Import synthetic UTF-8 text up to 5 MB or PDFs up to 20 MB and 200 pages. AMIGO keeps an unencrypted local copy.</p>
    {isTauri() ? <>
      <button className="primary" disabled={libraryLocked} onClick={() => void chooseFile()}>Import file</button>
      <p role="status">{status}</p>
      {files.length > 0 && <ul aria-label="Imported files">{files.map(([id, name]) =>
        <li key={id}>
          <button type="button" disabled={libraryLocked} onClick={() => void openFile(id)}>{name}</button>{" "}
          <button type="button" disabled={libraryLocked} aria-label={`Remove copy of ${name}`} onClick={() => setPendingDelete([id, name])}>Remove copy</button>
        </li>
      )}</ul>}
      {pendingDelete && <section aria-labelledby="remove-copy-heading">
        <h2 id="remove-copy-heading">Remove managed copy?</h2>
        <p>AMIGO will delete its copy of {pendingDelete[1]}. Your original file will stay in place.</p>
        <button type="button" disabled={busy} onClick={() => setPendingDelete(null)}>Cancel removal</button>{" "}
        <button type="button" disabled={busy} onClick={() => void deleteFile(pendingDelete[0])}>Delete managed copy</button>
      </section>}
      {preview && <article className="response">
        <h2>{preview[0]}</h2>
        <form onSubmit={search}>
          <label htmlFor="document-mode">Search mode</label>
          <select id="document-mode" value={question ? "question" : "phrase"} disabled={libraryLocked}
            onChange={event => { setQuestion(event.target.value === "question"); setQuery(""); setEvidence([]); setStatus(""); }}>
            <option value="phrase">Find a phrase</option>
            <option value="question">Ask this file</option>
          </select>
          <label htmlFor="document-query">{question ? "Question about this file" : "Find a phrase in this file"}</label>
          <input id="document-query" value={query} maxLength={160} disabled={libraryLocked} onChange={event => setQuery(event.target.value)} />
          <button disabled={libraryLocked || !query.trim()}>{question ? "Find answer excerpts" : "Find evidence"}</button>
        </form>
        {evidence.length > 0 && <ol aria-label="Document evidence">{evidence.map((item, index) =>
          <li key={index}>
            <blockquote>{item.text}</blockquote>
            <cite>{preview[0]}{item.page !== null ? ` · Page ${item.page}` : ""}</cite>
          </li>
        )}</ol>}
        <p>{preview[1].toLocaleString()} bytes{preview[3] ? " · First 4,000 characters shown" : ""}</p>
        <pre className="message-prompt" style={{ whiteSpace: "pre-wrap", overflowWrap: "anywhere" }}>{preview[2]}</pre>
        <button disabled={libraryLocked} onClick={() => { setPreview(null); setSelected(null); setEvidence([]); setStatus("Preview cleared."); }}>Clear preview</button>
      </article>}
    </> : <p>File preview is available in the desktop app.</p>}
  </section>;
}
