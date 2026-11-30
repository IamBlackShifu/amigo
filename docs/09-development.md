# G0 development and verification

This is a development-only foundation using synthetic data. The React preview, Python test service and Rust broker are independently verified components; they are not yet connected into a functioning assistant.

## Quick start

From the repository root on Windows, with Node 22.14+, Python 3.13 and Rust installed:

```powershell
npm ci --ignore-scripts
py -3.13 -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r services/intelligence/requirements.lock
npm run dev
```

Open http://127.0.0.1:1420. The development server binds loopback only. Production assets are built with `npm run build`. Runtime assets use no external fonts, images or CDNs.

Run all available local checks with:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1
```

The UI tests use an installed Microsoft Edge on Windows. In CI they use Playwright Chromium. For another development OS, set `CI=true` and run `npx playwright install chromium`, or adjust the browser channel explicitly.

Linux equivalent:

```sh
npm ci --ignore-scripts
python3.13 -m venv .venv
.venv/bin/python -m pip install -r services/intelligence/requirements.lock
npm run build
npm test
cargo test --workspace --locked
PYTHONPATH=services/intelligence .venv/bin/python -m unittest discover -s services/intelligence/tests -v
.venv/bin/python -m ruff check services/intelligence
npx pyright --project services/intelligence --pythonpath .venv/bin/python
CI=true npm run test:ui
```

Linux commands are provided for CI; they have not been executed on this Windows host.

## Native desktop

Tauri 2.13.0 and tauri-build 2.8.0 require Rust 1.92 or newer; the detected Rust 1.89 cannot build them. The core broker workspace builds on 1.89. No toolchain upgrade or system prerequisite installation is performed automatically.

After installing a compatible Rust toolchain and the documented platform prerequisites:

```powershell
npm run tauri -- dev
npm run tauri -- build --no-bundle
```

Windows needs MSVC build tools and WebView2. Linux needs WebKitGTK and its platform build dependencies. Installer bundling is disabled at G0. See [official Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

The native shell registers no commands, plugins or sidecars. Its capability permissions are empty and release CSP disallows network connections. A successful web build is not a verified native desktop launch.

## Service and broker

The Python service is an ASGI app factory tested in-process. There is intentionally no HTTP server command. It requires a per-instance bearer secret, rejects all browser Origin headers, limits request bodies and active streams, and sanitizes validation errors. Do not expose it through an external server. Production transport and OS isolation are unresolved (ADR 0004).

`cargo run --locked -p action-broker` prints a redacted denial for a fixed synthetic proposal. It accepts no external commands and executes no tools. Audit events are returned to the caller, not durably stored. No approval flow is implemented.

The UI demo streams locally and has no connection to Python or Rust. Memory, files, tasks, provider configuration and Sentinel analysis are visibly marked as future scope. Cancel retains the partial response. Refresh discards all UI state.

## Contracts and migrations

`contracts/action.schema.json` defines the G0 action envelope. Rust validates equivalent bounds with serde; Python uses strict Pydantic types; TypeScript validates with Ajv. The same 14 fixtures exercise all three. Caller-supplied actor/approval fields and nonempty arguments are forbidden. A syntactically valid proposal is still denied by policy.

The recognized `demo.noop` proposal returns `tools_disabled`; unknown capabilities return `unknown_capability`. There is no executable capability. This narrows the illustrative architecture contract deliberately: authenticated identity must come from a future trusted transport.

Migration 0001 runs only against a disposable in-memory test database. It creates a version table, profiles and a redacted audit table. Rollback means discarding that test database. No persistent user-data migration or encryption is claimed.

## Dependency decisions

Direct npm and Rust dependencies are exact pins; npm and Cargo lock transitive versions. `requirements.lock` freezes the resolved Python environment, including test tools. Dependencies were resolved from their official registries; lock refresh is an explicit maintenance action. No cloud account or API key is needed.

Reviewed documentation: [React](https://react.dev/versions), [Vite](https://vite.dev/guide/), [Tauri](https://v2.tauri.app/develop/), [FastAPI](https://fastapi.tiangolo.com/), [Pydantic](https://docs.pydantic.dev/latest/), [Serde](https://github.com/serde-rs/serde). Direct dependencies use MIT, Apache-2.0 or BSD-family licenses; application licensing remains an owner decision. A complete transitive license/SBOM review remains release work.

## Security boundary and remaining work

Untrusted inputs include prompts and action JSON. Python has no broker route or executable tools; the broker has no effect implementation. Typed parsing and deterministic denial are enforced and tested. These are application controls, not a sandbox against a compromised process or same-user malware.

No vault, encrypted storage, persistent audit, real model, file parser, reminder scheduler, IPC lifecycle or updater is implemented. No sensitive pilot data should be used. Full approval/replay protection is G3 work: G0 simply denies all proposals, including forged approvals.

CI defines Windows/Linux builds, formatting, types, unit/integration/browser tests, native compilation and dependency review on pull requests. Workflow files existing locally do not mean hosted CI has passed. G1 should begin only after reviewing G0 evidence and resolving the native build environment.
