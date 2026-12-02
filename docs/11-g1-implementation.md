# G1 implementation report

Date: 1 December 2026. Branch: feature/g1-chat.

## Delivered behavior

The native desktop now owns the Python demo worker and streams its responses through typed Tauri channels. Cancellation closes the provider operation and preserves partial output. Provider selection offers Demo, local Ollama and OpenAI, with no automatic fallback. OpenAI requires an OS-vault key and a Rust-triggered native system confirmation showing the exact request before any cloud send.

History is bounded to 20 in-memory exchanges. Credentials use Windows Credential Manager / Linux Secret Service. General tools remain denied. The interface uses Bahnschrift with Palatino headings; the Windows render was visually inspected.

## Changed areas

- `crates/chat-runtime/`: request policy, single-use tickets, adapters, bounded stream parsing, private-worker lifecycle, OS vault and redacted in-memory audit.
- `apps/desktop/src-tauri/`: typed command bridge, explicit local-window permissions, Rust-owned native cloud confirmation and IPC-only frontend CSP.
- `apps/desktop/src/ChatPanel.tsx`, `chat.ts`, and styles: connected chat, provider settings, exact-message consent, history and typography.
- `services/intelligence/worker.py`: bounded one-request pipe protocol; no network listener.
- `tests/ui/providers.spec.ts`, worker tests and Rust tests: provider, cancellation, native-consent payload, denial audit and negative-path evidence.
- `rust-toolchain.toml`, both Cargo locks, npm lock, CI and scripts: reproducible Rust 1.92 build and native smoke checks.
- ADR 0006 and development/progress documentation.

## Executed evidence

| Command/check | Exit/result |
|---|---|
| `npm run build` | 0; TypeScript checks and production assets built |
| `npm run test:ui` | 0; five browser tests passed after correcting the Tauri mock and limiting browser concurrency |
| `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1` | 0; Node tests (2), default workspace Rust tests (13 passed, 2 environment-specific ignored), Python tests (7), browser tests (5), lint, type and build checks |
| `cargo +1.92.0 test -p chat-runtime --locked -- --include-ignored` | 0; all 11 tests including Python pipe cancellation and synthetic OS-vault round trip |
| `cargo +1.92.0 build --locked --features tauri/custom-protocol --manifest-path apps/desktop/src-tauri/Cargo.toml` | 0; Windows native executable built with Rust-owned native confirmation |
| `scripts/native-smoke.ps1` | 0; actual worker response, offline denial, native dialog contents and both Deny/Cancel paths |
| `cargo test --locked --features tauri/custom-protocol --manifest-path apps/desktop/src-tauri/Cargo.toml` | 0; explicit-Send-only native consent result test |

The Windows smoke now inspects the actual native dialog for the exact synthetic prompt, destination and model, then exercises both Deny and Cancel. Both return a denied terminal event. The native consent-result unit test accepts only the explicit Send result; generic OK/Yes and cancellation are rejected. Live Ollama/OpenAI calls were not made.

The vault test used a uniquely named entry under `com.iloc.amigo.test` and deleted it. No real credentials, paid requests or live model calls were used.

## Acceptance mapping

- **T01:** native app starts without an API key; the real demo worker responds. Browser demo also works. This does not implement future reminder tasks.
- **T02:** partial cancellation is verified in the actual Rust/Python worker path and browser preview. Native channel delivery and successful completion are smoke-tested.
- **T03:** immutable provider selection, offline denial and no-fallback failure paths are tested. Provider wire parsing uses synthetic local fixtures; no live Ollama/OpenAI compatibility result is claimed.

## Security review limitation

The Codex Security plugin returned “Review changes requires a non-bare Git worktree with a resolvable HEAD” for this working tree, while local Git resolves HEAD `db106c284e134df2f30647d28725c220cd32936a`. No scan identity or report was created. Daybreak access was also reported as not granted.

The [security diff skill](C:/Users/DELL/.codex/plugins/cache/openai-curated-remote/codex-security/0.1.33/skills/security-diff-scan/SKILL.md) requires reporting the blocker “without creating a replacement scan or shell-authored canonical files.” This implementation report is not a substitute security scan. No no-findings claim is made.

During continuation, direct inspection found that the original cloud confirmation lived only in the webview; an invocation of the granted `run_chat` command could bypass that UI. The cloud path now prompts through the native dialog API from Rust before `Runtime::run`, and the webview no longer grants a dialog plugin permission. This code change addresses that specific gap but is not a formal security scan or complete security review.

Functional and negative-path tests cover input bounds, immutable tickets, replay/expiry, offline revocation, cancellation identity, stream termination, credential validation and no implicit fallback. They do not establish OS isolation or a complete vulnerability assessment.

## Remaining limits

G1 implementation is reviewable and Windows functional evidence is available. Formal security review remains blocked; do not represent the gate as fully closed until that review is resolved. Linux native/vault runtime and live provider compatibility remain unverified. UI history and audit are transient; production encrypted persistence, packaged Python distribution, signed installers and full action approvals remain later work.

The private Python worker is development-packaged from the repository virtual environment. Ollama is a separately trusted daemon, not a sandbox boundary. Cloud costs and provider retention depend on the selected account/model. Cancel cannot recall data already transmitted.

No G2 work was started.

## Review and continuation after owner changes

Preserved the owner's Rust-owned confirmation, escaped-prompt display, denial audit and removal of webview approval authority. Review found that the initial Send-first dialog made approval the default action. The dialog now presents Deny first and uses the typed result API; only the custom Send result authorizes transmission. A separate Cancel action remains available for dismissal.

The native smoke harness locates only the test process's exact confirmation window. It validates the synthetic payload and invokes only Deny or Cancel. The test's task-dialog IDs are tied to the locked rfd 0.16.1 implementation and fail closed if that dependency changes. No test clicks Send or accesses a real provider. Native consent unit tests were added to CI.

Denied/cancelled/failed exchanges now show terminal placeholder text instead of remaining visually stuck waiting for output. Formal security scan, Linux runtime and live-provider coverage limitations remain unchanged.