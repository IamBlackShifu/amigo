import { isTauri } from "@tauri-apps/api/core";
import { useState } from "react";
import { memoryRequest as request, type Memory } from "./memory";

export function MemoryPanel() {
  const [fact, setFact] = useState("");
  const [source, setSource] = useState("");
  const [query, setQuery] = useState("");
  const [editing, setEditing] = useState<string>();
  const [results, setResults] = useState<Memory[]>([]);
  const [status, setStatus] = useState("");
  const [busy, setBusy] = useState(false);
  const native = isTauri();

  function clearEditor() {
    setEditing(undefined);
    setFact("");
    setSource("");
  }

  async function perform(action: () => Promise<void>) {
    setBusy(true);
    setStatus("");
    try {
      await action();
    } catch {
      setStatus("Memory request failed. Search again to check the saved state.");
    } finally {
      setBusy(false);
    }
  }

  return <section className="memory-panel">
    <h1>Your memory, on your terms.</h1>
    <p className="lead">Save synthetic facts with their sources. Memory stays in local development storage.</p>
    {!native ? <p>Memory storage is available in the desktop app.</p> : <>
      <form onSubmit={event => {
        event.preventDefault();
        void perform(async () => {
          if (editing) {
            const updated = await request<boolean>("edit", [editing, fact, source]);
            setResults(previous => previous.filter(memory => memory.id !== editing));
            setStatus(updated ? "Fact updated." : "This fact is no longer saved.");
          } else {
            await request<Memory>("save", [fact, source]);
            setStatus("Fact saved.");
          }
          clearEditor();
        });
      }}>
        <fieldset disabled={busy}>
          <legend>{editing ? "Edit fact" : "Save a fact"}</legend>
          <label>Fact<textarea required maxLength={4096} value={fact} onChange={event => setFact(event.target.value)} /></label>
          <label>Source<input required maxLength={256} value={source} onChange={event => setSource(event.target.value)} /></label>
          <button className="primary" disabled={!fact.trim() || !source.trim()}>{editing ? "Save changes" : "Save fact"}</button>
          {editing && <button type="button" onClick={clearEditor}>Cancel edit</button>}
        </fieldset>
      </form>
      <form onSubmit={event => {
        event.preventDefault();
        void perform(async () => {
          setResults([]);
          const matches = await request<Memory[]>("search", [query]);
          setResults(matches);
          setStatus(matches.length ? `${matches.length} matching facts shown.` : "No matching facts.");
        });
      }}>
        <fieldset disabled={busy}>
          <legend>Recall a fact</legend>
          <label>Search saved facts<input required maxLength={256} value={query} onChange={event => setQuery(event.target.value)} /></label>
          <button disabled={!query.trim()}>Search</button>
        </fieldset>
      </form>
      <p role="status">{status}</p>
      {results.map(memory => <article key={memory.id}>
        <p>{memory.text}</p>
        <p>Source: {memory.source}</p>
        <button disabled={busy} onClick={() => {
          setEditing(memory.id);
          setFact(memory.text);
          setSource(memory.source);
        }}>Edit fact</button>
        <button disabled={busy} onClick={() => void perform(async () => {
          const deleted = await request<boolean>("delete", [memory.id]);
          setResults(previous => previous.filter(item => item.id !== memory.id));
          if (editing === memory.id) clearEditor();
          setStatus(deleted ? "Fact deleted." : "This fact is no longer saved.");
        })}>Delete fact</button>
      </article>)}
    </>}
  </section>;
}
