# Development setup — G1

This build is for synthetic data. It has a native Windows chat path, a browser-only demo preview, fixed provider adapters and an OS credential vault. Process isolation and encrypted persistent storage are not implemented.

## Setup and run

Prerequisites: Node 22.14+, Python 3.13, rustup, and the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/). The repository pins Rust 1.92.0 without changing your global default toolchain.

From the repository root on Windows:

```powershell
npm ci --ignore-scripts
py -3.13 -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r services/intelligence/requirements.lock
npm run tauri -- dev
```

For the browser demo only, run `npm run dev` and open http://127.0.0.1:1420. Real providers and vault commands are disabled in the browser preview.

To build a native development executable with embedded assets:

```powershell
npm run build
cargo build --locked --features tauri/custom-protocol --manifest-path apps/desktop/src-tauri/Cargo.toml
.\apps\desktop\src-tauri\target\debug\amigo-desktop.exe
```

The native build uses the repository's fixed Python virtual-environment and worker paths. Moving the executable to another machine is not supported yet. Bundled Python sidecars and installers are G4 work.

Linux setup uses `python3.13 -m venv .venv` and `.venv/bin/python -m pip install -r services/intelligence/requirements.lock`. Install the platform prerequisites before native compilation; native confirmation uses the desktop's XDG portal service. Linux commands are represented in CI; hosted CI and Linux runtime results have not been observed here.

## Provider behavior

- **Demo:** native desktop streams from a Python worker over inherited pipes. The browser streams its labeled TypeScript preview. No external model is contacted.
- **Ollama:** sends only the current message to the fixed loopback endpoint at 127.0.0.1:11434. Supply the name of an already installed local model. Nothing is pulled automatically. Model names containing “cloud” are rejected. The independently administered Ollama daemon must be configured for local-only operation.
- **OpenAI:** blocked by default. Save a key in the OS vault, enter a supported model name and unblock direct cloud requests. Each request gets a 60-second single-use ticket; Rust opens a native system confirmation that displays the destination, model, limits and exact message (control characters escaped). A direct Tauri command call cannot bypass this confirmation. No automatic failover exists.

Windows uses Credential Manager; Linux uses Secret Service. The key is never read back into the UI. Vault failures produce an error without plaintext fallback. Tests use a separate synthetic vault entry and remove it.

History retains at most 20 exchanges in memory. Clear history removes those entries; restarting clears everything. Earlier messages are not silently sent as provider context. Cancellation retains the partial answer. Provider errors retain the selected provider and display a bounded error code.

Cloud requests reserve input bytes plus output/protocol allowance from a conservative 32,768-unit session budget. Output is capped at 512 tokens per request. This is not a monetary price estimate. Already transmitted content and provider charges cannot be undone by cancellation.

## Verification commands

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1
cargo test -p chat-runtime --locked owned_python_worker -- --include-ignored
cargo test -p chat-runtime --locked os_vault_round_trip -- --include-ignored
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/native-smoke.ps1
```

The vault test requires an unlocked user vault. The native smoke test requires the embedded-assets build above and Windows WebView2. It launches the app hidden, temporarily enables a loopback WebView2 debugging port, exercises only synthetic demo/offline paths, captures `.local/g1-native.png`, then closes the test process. Normal app launches do not enable this debug port.

Browser tests use installed Edge locally and Playwright Chromium in CI. Screenshots are under ignored `test-results/`. The Linux browser equivalent is `CI=true npm run test:ui` after `npx playwright install chromium`.

## Contracts, migration and rollback

G0 action contracts and the deny-only general tool broker remain unchanged. G1 adds a strict native chat request type and `contracts/chat.schema.json`. Rust additionally enforces a UTF-8 byte limit, nonblank prompts and local-model restrictions.

There is no G1 database migration: history and the last 100 redacted chat audit outcomes are memory-only. Migration 0001 still runs only in a disposable test database. Rollback to G0 requires reverting the G1 code and locks; no user database conversion is necessary. Delete a saved OpenAI credential through the G1 UI before rolling back if it should not remain in the OS vault. Never manually dump vault contents.

## Build and security boundaries

The main local webview receives only six typed app commands. No shell, file or HTTP plugin permission is enabled. The native dialog plugin is available to Rust only; no dialog plugin commands are granted to the webview. CSP permits the Tauri IPC transport; provider network access is confined to Rust. Python has no listener and receives a minimal environment. It is not an OS-sandboxed process.

Native request tickets, OS-owned cloud confirmation, offline policy, resource limits, redirect/proxy rejection, and explicit provider routing are described in [ADR 0006](adr/0006-g1-chat-transport.md). General tool actions remain disabled.

Exact direct npm/Rust versions and transitive lockfiles are retained; Python dependencies remain frozen in `requirements.lock`. Icons are derived from the repository SVG using `node scripts/generate-icons.mjs`. Interface typography uses installed Bahnschrift and Palatino; proprietary font files are not redistributed. Linux falls back to local fonts.

See the [G1 implementation report](11-g1-implementation.md) for executed checks and remaining coverage. No production readiness, live-provider validation or Linux runtime validation is implied.

Native confirmation smoke coverage now includes a synthetic cloud proposal that is always rejected. The Windows helper verifies the dialog's displayed destination/model/prompt and exercises Deny and Cancel only. It uses the locked dialog dependency's action IDs and refuses to run after an unreviewed rfd version change. Normal application runs do not use this automation helper.
