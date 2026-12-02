import { StrictMode, useState } from "react";
import { createRoot } from "react-dom/client";
import { ChatPanel } from "./ChatPanel";
import { BrandMark } from "./BrandMark";
import "./styles.css";

const screens = ["Home", "Chat", "Memory", "Files", "Tasks", "Sentinel", "Settings"] as const;
type Screen = typeof screens[number];


function App() {
  const [screen, setScreen] = useState<Screen>("Home");
  const placeholders: Partial<Record<Screen, [string, string]>> = {
    Memory: ["Your memory, on your terms", "Saving, editing and source-linked recall arrive in G2. Nothing is stored in this demo."],
    Files: ["A library you choose", "File import and evidence-linked answers arrive in G2. This build cannot read your files."],
    Tasks: ["Room for what matters", "Durable reminders and daily briefings arrive in G4. No reminders are scheduled in this demo."],
  };

  return <div className="app">
    <a className="skip-link" href="#main">Skip to content</a>
    <aside className="sidebar">
      <div className="brand"><BrandMark className="brand-mark" /><div>AMIGO<small>ILOC / ZW</small></div></div>
      <p className="eyebrow">YOUR CONSTELLATION</p>
      <nav aria-label="Main navigation">{screens.map((name, index) =>
        <button key={name} aria-current={screen === name ? "page" : undefined} onClick={() => setScreen(name)}>
          <span className="nav-number" aria-hidden="true">0{index + 1}</span>{name}
        </button>
      )}</nav>
      <div className="sidebar-note"><span className="status-dot" aria-hidden="true" /> System awake<small>G1 / Connected intelligence</small></div>
    </aside>
    <div className="workspace">
      <header><span>{screen}</span><div className="badges"><span className="badge">Explicit provider choice</span><span className="badge">Sentinel: tools disabled</span></div></header>
      <main id="main" tabIndex={-1}>
        <div className="notice"><span aria-hidden="true">◆</span> Development build / Synthetic examples only / Encryption and OS isolation pending</div>
        {screen === "Home" && <>
          <section className="hero">
            <div className="hero-copy">
              <p className="eyebrow">ROOTED HERE / REACHING FORWARD</p>
              <h1>Intelligence with<br /><em>memory, rhythm, purpose.</em></h1>
              <p className="lead">Your context stays close. Your choices stay sovereign.<br />Begin with a local companion built for the worlds ahead.</p>
              <button className="primary" onClick={() => setScreen("Chat")}>Enter the constellation <span aria-hidden="true">↗</span></button>
            </div>
            <div className="hero-sigil" aria-hidden="true"><BrandMark /></div>
          </section>
          <div className="cards">
            <article><span className="card-label">01 / ANCESTRAL MEMORY</span><h2>Remember with consent.</h2><p>Future memory will be explicit, inspectable and removable. No personal facts are saved yet.</p><span className="tag">Planned / G2</span></article>
            <article><span className="card-label">02 / SOVEREIGNTY</span><h2>Your word is authority.</h2><p>Rust controls provider access. General tool actions remain disabled.</p><span className="tag">Sentinel / active</span></article>
            <article><span className="card-label">03 / HORIZON</span><h2>Move with intention.</h2><p>Reminders and briefings will follow the tested core. This preview schedules nothing.</p><span className="tag">Planned / G4</span></article>
          </div>
        </>}
        <div hidden={screen !== "Chat"}><ChatPanel /></div>
        {placeholders[screen] && <section><p className="eyebrow">COMING AFTER THE FOUNDATION</p><h1>{placeholders[screen]![0]}</h1><p className="lead">{placeholders[screen]![1]}</p><div className="empty-state">Nothing here yet. Your workspace begins empty.</div></section>}
        {screen === "Sentinel" && <section><p className="eyebrow">POLICY FOUNDATION</p><h1>Authority stays explicit.</h1><p className="lead">The tool allowlist remains empty. Chat destinations are fixed in Rust; cloud messages require explicit confirmation.</p><div className="cards"><article><h2>Execution disabled</h2><p>No shell, filesystem or elevated tools are exposed. Only the two fixed model endpoints are available.</p></article><article><h2>Bound to your message</h2><p>Cloud confirmation is single-use and expires after 60 seconds. General action approval workflows arrive in G3.</p></article><article><h2>Limits are visible</h2><p>This is not endpoint protection. OS sandboxing and persistent audit storage are not implemented.</p></article></div></section>}
        {screen === "Settings" && <section><p className="eyebrow">DEVELOPMENT CONFIGURATION</p><h1>Local by construction.</h1><dl><dt>Provider</dt><dd>Demo, local Ollama, or explicitly approved OpenAI</dd><dt>Cloud connections</dt><dd>Blocked by default; controlled from Chat</dd><dt>Storage</dt><dd>Transient UI state only; no chat persistence</dd><dt>Python service</dt><dd>Desktop-owned demo worker over private pipes; browser preview remains independent</dd><dt>Security status</dt><dd>Tools disabled; encryption and process isolation pending</dd></dl></section>}
      </main>
      <footer><span className="footer-brand"><BrandMark /> AMIGO / ILOC</span><span>G1 / ROOTED INTELLIGENCE / VERIFIED IN STEPS</span></footer>
    </div>
  </div>;
}

createRoot(document.getElementById("root")!).render(<StrictMode><App /></StrictMode>);
