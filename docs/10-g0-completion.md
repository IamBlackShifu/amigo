# G0 completion report

## 1. Executive implementation summary

G0 is implemented as a development-only foundation. The repository contains a React/Tauri desktop shell, typed demo streaming provider, Rust Sentinel policy and deny-by-default broker, Python ASGI service scaffold, SQLite migration tests, cross-language contracts, CI and persistent engineering instructions.

No cloud provider, executable action, persistent production database, credential vault, approval workflow, OS sandbox or native endpoint protection is claimed.

## 2. Complete repository structure

```text
.
├── .github/workflows/
├── apps/desktop/
│   ├── src/
│   └── src-tauri/
├── contracts/
├── crates/
│   ├── action-broker/
│   ├── platform/
│   └── sentinel-policy/
├── docs/
│   └── adr/
├── fixtures/
├── migrations/
├── os/
├── scripts/
├── services/intelligence/
│   ├── amigo/
│   └── tests/
└── tests/
    └── ui/
```

## 3. Implemented components

- Premium Tauri/React shell with dark/light themes, navigation and responsive layouts.
- Truthful demo status, chat cancellation and G2/G3/G4 placeholder workspaces.
- Deterministic TypeScript and Python demo providers with no outbound requests.
- Strict action JSON Schema, TypeScript Ajv validation and Python Pydantic validation.
- Rust policy library and broker with an empty execution allowlist.
- In-process authenticated FastAPI ASGI scaffold with origin and body limits.
- Synthetic SQLite migration and redacted audit evidence schema.
- Platform adapter reporting unsupported operations explicitly.
- Windows and Linux CI jobs, CodeQL analysis and dependency review.

## 4. Architecture decisions

- ADR 0001: SQLite for G0, with encryption deferred.
- ADR 0002: Rust is the deterministic authority boundary; G0 executes no capability.
- ADR 0003: Providers use a typed asynchronous protocol and no silent fallback.
- ADR 0004: G0 uses an in-process ASGI app, not an exposed network listener.
- ADR 0005: Tauri/React and independent Rust/Python modules preserve Windows/Linux portability.

## 5. Dependencies

Exact direct npm dependencies include React, Ajv, TypeScript, Vite, Playwright and Tauri CLI. Rust dependencies include exact Serde and Serde JSON releases plus Tauri packages for the desktop crate. Python dependencies are frozen in `services/intelligence/requirements.lock` and include FastAPI, Pydantic, HTTPX and JSON Schema tooling.

Lockfiles exist for npm, Cargo and Python. A complete transitive-license/SBOM review remains release work.

## 6. Build and installation

```powershell
npm ci --ignore-scripts
py -3.13 -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r services/intelligence/requirements.lock
npm run dev
```

Linux setup is documented in `docs/09-development.md`. Native Tauri compilation remains blocked locally until Rust and platform prerequisites meet the Tauri requirement.

## 7. Automated test execution

Executed on Windows 11 with Node 22.14.0, Python 3.13.3 and Rust 1.89.0:

| Check | Result |
|---|---|
| TypeScript typecheck | Pass |
| Node contract/demo tests | 2 passed |
| Vite production build | Pass |
| Rust fmt/clippy/core tests | 4 unit tests passed across broker, policy and platform crates |
| Python Ruff lint/format | Pass |
| Python Pyright | 0 diagnostics |
| Python unittest suite | 5 passed |
| Playwright UI tests | 2 passed |

No Linux host CI run or native desktop launch was available in this environment.

## 8. Security controls

- Deny-by-default broker and empty execution allowlist.
- Unknown, malformed, oversized and caller-forged action requests denied.
- Approval/actor fields rejected at schema and typed-contract boundaries.
- Browser origins and external ASGI binding denied in G0.
- Per-instance bearer secret required by the test ASGI factory.
- No shell, elevation, filesystem, network or plugin capability exposed.
- Synthetic fixtures and redacted audit events.
- CSP and Tauri capability permissions deny native network/connect behavior.
- Offline demo and no default outbound calls.

## 9. Known defects and limitations

- Rust 1.89 is below the Tauri 2.13/tauri-build 2.8 requirement.
- Native desktop launch is unverified.
- UI and Python demo streams are not yet connected.
- Storage is disposable and not encrypted.
- No persistent audit, credential vault or approval replay implementation.
- Linux and native visual/accessibility validation remain unexecuted locally.
- A private vulnerability-reporting channel and incident owner are not established.

## 10. G0 acceptance matrix

| Criterion | Status |
|---|---|
| Desktop shell runs or blocker documented | Met: web preview runs; native blocker documented |
| Deterministic fake provider streaming | Met and tested |
| Contract tests pass where run | Met |
| Unknown/forged tool requests denied | Met |
| No default outbound calls | Met |
| Fresh clone setup documented | Met |
| No secret in repository | Met |
| Unsupported claims excluded | Met |
| CI for Windows/Linux defined | Met as configuration; hosted runs not executed |

## 11. Recommended next steps

Stop at G0. Product-owner approval is required before G1. G1 should connect the desktop to the provider service, implement vault/provider configuration and add authenticated desktop-owned IPC only after selecting a supported Rust toolchain and sandbox/transport design.
