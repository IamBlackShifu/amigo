import { StrictMode, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { demoStream } from "./demo";
import "./styles.css";

const screens = ["Home", "Chat", "Memory", "Files", "Tasks", "Sentinel", "Settings"] as const;
type Screen = typeof screens[number];
type Status = "idle" | "streaming" | "completed" | "cancelled";

function App() {
  const [screen, setScreen] = useState<Screen>("Home");
  const [prompt, setPrompt] = useState("");
  const [answer, setAnswer] = useState("");
  const [status, setStatus] = useState<Status>("idle");
  const controller = useRef<AbortController | null>(null);
  useEffect(() => () => controller.current?.abort(), []);

  async function send(event: React.SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!prompt.trim() || controller.current) return;
    const current = new AbortController();
    controller.current = current;
    setAnswer("");
    setStatus("streaming");
    try {
      for await (const text of demoStream(current.signal)) {
        setAnswer((previous) => previous + text);
      }
      setStatus(current.signal.aborted ? "cancelled" : "completed");
    } finally {
      controller.current = null;
    }
  }

  const placeholders: Partial<Record<Screen, [string, string]>> = {
    Memory: ["Your memory, on your terms", "Saving, editing and source-linked recall arrive in G2. Nothing is stored in this demo."],
    Files: ["A library you choose", "File import and evidence-linked answers arrive in G2. This build cannot read your files."],
    Tasks: ["Room for what matters", "Durable reminders and daily briefings arrive in G4. No reminders are scheduled in this demo."],
  };

  return <div className="app">
    <a className="skip-link" href="#main">Skip to content</a>
    <aside className="sidebar">
      <div className="brand"><span className="brand-mark" aria-hidden="true">a</span><div>AMIGO<small>by ILOC</small></div></div>
      <p className="eyebrow">YOUR WORKSPACE</p>
      <nav aria-label="Main navigation">{screens.map((name, index) =>
        <button key={name} aria-current={screen === name ? "page" : undefined} onClick={() => setScreen(name)}>
          <span className="nav-number" aria-hidden="true">0{index + 1}</span>{name}
        </button>
      )}</nav>
      <div className="sidebar-note"><span className="status-dot" aria-hidden="true" /> Development demo<small>G0 · Foundation</small></div>
    </aside>
    <div className="workspace">
      <header><span>{screen}</span><div className="badges"><span className="badge">Local demo</span><span className="badge">Sentinel: tools disabled</span></div></header>
      <main id="main" tabIndex={-1}>
        <div className="notice">Development build · Synthetic examples only. Encryption and OS isolation are not implemented.</div>
        {screen === "Home" && <>
          <p className="eyebrow">A QUIETER PLACE TO BEGIN</p>
          <h1>Make space for<br /><em>what matters.</em></h1>
          <p className="lead">A personal companion, built around your context.<br />Start with a small, entirely local demonstration.</p>
          <button className="primary" onClick={() => setScreen("Chat")}>Try the demo <span aria-hidden="true">↗</span></button>
          <div className="cards">
            <article><span className="card-label">01 / CONTEXT</span><h2>Remember deliberately.</h2><p>Future memory will be explicit, inspectable and removable. No personal facts are saved yet.</p><span className="tag">Planned · G2</span></article>
            <article><span className="card-label">02 / AUTHORITY</span><h2>You stay in control.</h2><p>The Rust policy scaffold denies every action. This interface has no executable tools.</p><span className="tag">G0 policy foundation</span></article>
            <article><span className="card-label">03 / FOCUS</span><h2>Keep the next step clear.</h2><p>Reminders and briefings will follow the tested core. This preview schedules nothing.</p><span className="tag">Planned · G4</span></article>
          </div>
        </>}
        {screen === "Chat" && <section className="chat">
          <p className="eyebrow">LOCAL PREVIEW</p><h1>A conversation starts here.</h1>
          <p className="lead">This deterministic preview returns the same response to every prompt. No AI model is connected.</p>
          <form onSubmit={send}>
            <label htmlFor="prompt">Your message <span className="muted">(synthetic examples only)</span></label>
            <textarea id="prompt" value={prompt} maxLength={4096} onChange={event => setPrompt(event.target.value)} placeholder="Try: Help me plan a demo day" required />
            <div className="form-actions"><button className="primary" disabled={status === "streaming" || !prompt.trim()} type="submit">Send demo message</button><button type="button" disabled={status !== "streaming"} onClick={() => controller.current?.abort()}>Cancel response</button></div>
          </form>
          <div className="response" aria-label="Demo response"><span className="card-label">AMIGO / DEMO</span><p>{answer || "Your demo response will appear here."}</p></div>
          <p role="status">{status === "idle" ? "Ready. Messages are not persisted." : "Response " + status + "."}</p>
        </section>}
        {placeholders[screen] && <section><p className="eyebrow">COMING AFTER THE FOUNDATION</p><h1>{placeholders[screen]![0]}</h1><p className="lead">{placeholders[screen]![1]}</p><div className="empty-state">Nothing here yet. Your workspace begins empty.</div></section>}
        {screen === "Sentinel" && <section><p className="eyebrow">POLICY FOUNDATION</p><h1>Authority stays explicit.</h1><p className="lead">G0 has an empty tool allowlist. No model output can authorize an action.</p><div className="cards"><article><h2>Execution disabled</h2><p>No shell, network, filesystem or elevated tools are exposed.</p></article><article><h2>Approvals arrive in G3</h2><p>The broker rejects caller-supplied identity and approval fields. There are no pending approvals.</p></article><article><h2>Limits are visible</h2><p>This is not endpoint protection. OS sandboxing and persistent audit storage are not implemented.</p></article></div></section>}
        {screen === "Settings" && <section><p className="eyebrow">DEVELOPMENT CONFIGURATION</p><h1>Local by construction.</h1><dl><dt>Provider</dt><dd>Demo only · no API key required</dd><dt>Cloud connections</dt><dd>None implemented</dd><dt>Storage</dt><dd>Transient UI state only; no chat persistence</dd><dt>Python service</dt><dd>Separate in-process test scaffold; not connected to this preview</dd><dt>Security status</dt><dd>Tools disabled; encryption and process isolation pending</dd></dl></section>}
      </main>
      <footer>AMIGO by ILOC <span>G0 / Built with intention. Verified in steps.</span></footer>
    </div>
  </div>;
}

createRoot(document.getElementById("root")!).render(<StrictMode><App /></StrictMode>);
