import { useEffect, useRef, useState } from "react";
import * as chat from "./chat";
import { withMemoryContext } from "./memory";

type Entry = { id: string; prompt: string; provider: chat.Provider; model: string; answer: string; status: string; error?: string };

export function ChatPanel() {
  const [provider, setProvider] = useState<chat.Provider>("demo");
  const [model, setModel] = useState("");
  const [prompt, setPrompt] = useState("");
  const [memoryQuery, setMemoryQuery] = useState("");
  const [offline, setOffline] = useState(true);
  const [entries, setEntries] = useState<Entry[]>([]);
  const [status, setStatus] = useState("Ready. Session history is not saved to disk.");
  const [busy, setBusy] = useState(false);
  const [secret, setSecret] = useState("");
  const [vaultStatus, setVaultStatus] = useState("");
  const active = useRef<string | null>(null);
  const mounted = useRef(true);
  useEffect(() => { mounted.current = true; return () => {
    mounted.current = false;
    if (active.current) void chat.cancel(active.current).catch(() => {});
  }; }, []);

  async function execute(next: chat.Proposal) {
    if (active.current) return;
    active.current = next.id;
    setBusy(true);
    setStatus(next.request.provider === "openai"
      ? "Waiting for native cloud confirmation."
      : "Response streaming.");
    setEntries(items => [...items.slice(-19), {
      id: next.id, prompt: next.request.prompt, provider: next.request.provider,
      model: next.request.model, answer: "", status: "streaming",
    }]);
    try {
      await chat.run(next, event => {
        if (!mounted.current || event.request_id !== active.current) return;
        setEntries(items => items.map(item => item.id === next.id ? {
          ...item, answer: item.answer + event.text,
          status: event.kind === "delta" ? "streaming" : event.kind,
          error: event.code ?? undefined,
        } : item));
        if (event.kind !== "delta") {
          setStatus(event.kind === "denied"
            ? "Cloud request denied. Nothing was sent."
            : "Response " + event.kind + (event.code ? ": " + event.code : "") + ".");
        }
      });
    } catch (error) {
      if (mounted.current) {
        const code = chat.errorCode(error);
        setStatus("Response failed: " + code + ".");
        setEntries(items => items.map(item => item.id === next.id ? { ...item, status: "failed", error: code } : item));
      }
    } finally {
      active.current = null;
      if (mounted.current) setBusy(false);
    }
  }

  async function submit(event: React.SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    try {
      const query = memoryQuery.trim();
      setMemoryQuery("");
      const message = chat.native && provider !== "openai" && query
        ? await withMemoryContext(prompt, query)
        : prompt;
      const next = await chat.prepare({ provider, model, prompt: message });
      await execute(next);
    } catch (error) {
      const code = chat.errorCode(error);
      setStatus(code === "memory_context_too_large"
        ? "Memory and message exceed the request limit. Use a more specific memory search or a shorter message."
        : "Request denied: " + code + ".");
      setBusy(false);
    }
  }

  async function changeOffline(value: boolean) {
    try {
      await chat.setOffline(value);
      setOffline(value);
    } catch (error) { setStatus(chat.errorCode(error)); }
  }

  return <section className="chat">
    <p className="eyebrow">{chat.native ? "DESKTOP CHAT" : "BROWSER DEMO PREVIEW"}</p>
    <h1>A conversation starts here.</h1>
    <p className="lead">Choose where your message goes. Only the current message is sent; earlier exchanges stay in this session.</p>
    <div className="provider-controls">
      <label>Provider<select value={provider} disabled={busy} onChange={event => { setProvider(event.target.value as chat.Provider); setModel(""); setMemoryQuery(""); }}>
        <option value="demo">Demo · no model</option>
        <option value="ollama" disabled={!chat.native}>Ollama · this device</option>
        <option value="openai" disabled={!chat.native}>OpenAI · cloud</option>
      </select></label>
      {provider !== "demo" && <label>Model name<input value={model} maxLength={128} disabled={busy} onChange={event => setModel(event.target.value)} placeholder={provider === "ollama" ? "An already installed local model" : "A model enabled for your API account"} /></label>}
      <label className="check"><input type="checkbox" checked={offline} disabled={!chat.native} onChange={event => void changeOffline(event.target.checked)} /> Block direct cloud requests</label>
    </div>
    <p className="destination">{provider === "demo" ? "Deterministic demo. No external service is contacted." : provider === "ollama" ? "Destination: 127.0.0.1:11434 · An existing local Ollama service is required. Use local-only models; Ollama runs independently. Nothing is downloaded automatically." : "Destination: api.openai.com · Each message requires native system confirmation. API charges may apply; 512 output tokens per request, conservative 32,768-unit session request budget."}</p>
    {provider === "openai" && <details>
      <summary>API credential · OS vault</summary>
      <label htmlFor="api-key">OpenAI API key</label>
      <input id="api-key" type="password" autoComplete="off" spellCheck={false} value={secret} onChange={event => setSecret(event.target.value)} />
      <div className="form-actions">
        <button type="button" disabled={!secret} onClick={async () => { const value = secret; setSecret(""); try { await chat.saveKey(value); setVaultStatus("Credential saved in the OS vault."); } catch (error) { setVaultStatus(chat.errorCode(error)); } }}>Save credential</button>
        <button type="button" onClick={async () => { try { await chat.deleteKey(); setVaultStatus("Credential deleted."); } catch (error) { setVaultStatus(chat.errorCode(error)); } }}>Delete credential</button>
      </div>
      <p aria-live="polite">{vaultStatus}</p>
    </details>}
    <form onSubmit={submit}>
      <label htmlFor="prompt">Your message <span className="muted">(synthetic examples only)</span></label>
      <textarea id="prompt" value={prompt} maxLength={4096} onChange={event => setPrompt(event.target.value)} placeholder="Try: Help me plan a demo day" required disabled={busy} />
      {chat.native && provider !== "openai" && <label>
        Memory search for this message (optional)
        <input value={memoryQuery} maxLength={256} disabled={busy} onChange={event => setMemoryQuery(event.target.value)} />
        <small>Matching facts and sources are included in this request and shown in session history.</small>
      </label>}
      <div className="form-actions">
        <button className="primary" disabled={busy || !prompt.trim() || (provider !== "demo" && !model.trim()) || (provider === "openai" && offline)} type="submit">{provider === "demo" ? "Send demo message" : provider === "openai" ? "Review in system dialog" : "Send to local model"}</button>
        <button type="button" disabled={!busy} onClick={() => { if (active.current) void chat.cancel(active.current).catch(error => setStatus(chat.errorCode(error))); }}>Cancel response</button>
        <button type="button" disabled={busy || !entries.length} onClick={() => setEntries([])}>Clear session history</button>
      </div>
    </form>
    <p role="status">{status}</p>
    {!entries.length && <div className="response" aria-label="Demo response"><span className="card-label">AMIGO / DEMO</span><p>Your response will appear here.</p></div>}
    <div className="history" aria-label="Session history">{entries.map(entry => <article key={entry.id} className="response" aria-label={entry.provider === "demo" ? "Demo response" : "Model response"}>
      <span className="card-label">{entry.provider.toUpperCase()} {entry.model && "/ " + entry.model} · {entry.status}</span>
      <p className="message-prompt">{entry.prompt}</p><p className="message-answer">{entry.answer || (entry.status === "streaming" ? "Waiting for response…" : entry.status === "denied" ? "Request denied. Nothing was sent." : entry.status === "cancelled" ? "Response cancelled before any text arrived." : "No response received.")}</p>
      {entry.error && <p className="error">{entry.error}</p>}
    </article>)}</div>
  </section>;
}
