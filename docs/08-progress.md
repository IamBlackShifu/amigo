# Delivery progress

Updated 1 December 2026. G0 foundation delivered; its Windows native-build blocker is resolved. G1 Windows functional verification passes. Rust now enforces native system confirmation for each cloud send; formal security review remains blocked.

| Milestone | Status | Evidence |
|---|---|---|
| G0.1 Inspect baseline and toolchains | Complete | Design baseline preserved; Windows, Node 22.14, Python 3.13.3; project now pins Rust 1.92 |
| G0.2 Architecture decisions and contracts | Complete | Five initial ADRs, action schemas and 14 shared fixtures |
| G0.3 Deny-by-default broker and policy tests | Complete | Four original Rust tests still pass; general tools remain disabled |
| G0.4 Demo intelligence service and migration | Complete | Original service/migration tests still pass |
| G0.5 Desktop shell | Complete on Windows | Native compilation and actual WebView2 smoke test pass |
| G0.6 Locks, CI, smoke tests and handoff | Complete | Pinned dependencies, check scripts and Windows/Linux CI definitions |

## G1 milestones

| Milestone | Status | Evidence |
|---|---|---|
| G1.1 Afrofuturist visual identity | Complete on Windows | Agency FB display type, Bahnschrift interface type, orbital AMIGO mark, constellation geometry and regenerated native icons; browser assertion and light/dark/native visual inspection |
| G1.2 Native build verification | Complete on Windows | Rust 1.92 build with embedded assets; actual application launched and exercised |
| G1.3 Desktop-owned worker and IPC | Complete on Windows | WebView2 → Rust → private Python pipes; real streaming and cancellation tests |
| G1.4 OS vault and provider adapters | Implemented; synthetic verification complete | Windows vault round trip; fixed endpoints, offline/ticket/budget tests and provider wire fixtures; live providers untested |
| G1.5 Streaming, cancellation and history | Complete for G1 development scope | Native streaming, partial cancellation, 20-entry transient history and explicit provider failure behavior |
| G1.6 T01–T03 evidence and gate review | Functional checks pass; formal security review blocked | Deny-first native confirmation, explicit-Send-only result handling and automated Deny/Cancel checks; see docs/11-g1-implementation.md |

Verification: 15 Rust tests passed across the workspace when environment-specific tests are included, seven Python tests, two Node tests, five browser tests, native build and smoke test, lint/types/build checks. An additional native consent-result test passes; the actual Windows confirmation now has automated payload inspection and Deny/Cancel checks. No test authorizes a cloud send.

Linux native/vault execution and live provider compatibility remain unverified. Typography uses installed Windows fonts with Linux fallbacks; proprietary font files are not bundled. No paid provider requests or real secrets were used in tests.

G1 remains open for formal security review. The owner approved starting G2 on 3 December 2026 with the remaining G1 verification tracked below. Encryption, OS isolation, persistent history/audit and production packaging remain future work.

## G1 verification options

- Linux desktop and vault: run the app on a Linux desktop with a working Secret Service session and verify a synthetic credential round trip. The Ubuntu CI build and unit tests passed on `74ceadf`. This workstation only has Docker Desktop's internal WSL distribution.
- Live providers: verify Ollama with a synthetic prompt locally. Verify cloud compatibility separately with an authorized test account and explicit send consent.
- Formal security review: retry the G1 commit-range review from a Git worktree the scanner can resolve, with review access enabled. The source security workflow passed on `74ceadf`; the formal review remains pending.

## G2 milestones

| Milestone | Status | Acceptance |
|---|---|---|
| G2.1 Explicit local memory | Windows desktop and Demo context verified | Save with source and recall after actual restart (T04). Native Demo requests use current facts and omit edited-out or deleted evidence (T05). |
| G2.2 Explicit file import | Windows PDF picker and restart verified | Native picker imports a generated PDF, displays page-numbered text and reopens the managed copy after restart. Parser tests cover corrupt and oversized input. Grounded answers, full injection acceptance and Linux picker verification remain open (T06–T07, T16). |
| G2.3 Retrieval and citations | Extractive question flow and corpus checks implemented | Phrase and question modes return exact excerpts with source/page labels and abstain on no match. The curated corpus recovered 30 of 30 facts and abstained on 10 of 10 unknowns (T06). |
| G2.4 Document deletion | Verified on Windows | Native PDF smoke verified cancel, confirmed deletion, preview clearing, rejected retrieval and unchanged source hash (T12). |

The Memory screen uses the app-local development database via a fixed native command and a private Python worker. Chat offers a one-message memory search for Demo and local Ollama. It reads current rows at submit time and keeps source labels in the request. The Windows debug build and two-launch native smoke passed using synthetic data and Demo. Live Ollama output and Linux desktop memory runtime remain unverified. The database is unencrypted.

Files can import a picker-selected `.txt` file. Rust reads at most 5 MB plus one byte for overflow detection, stages the validated bytes, and renames the completed copy into the app-local development text library. The library lists and reopens copies by opaque ID. A preview shows the basename, size and up to 4,000 Unicode characters. Copies are unencrypted and intended for synthetic data. The development library admits up to 20 imports in one running application. There is no persistent index or provider connection.

The native Files flow validates picker-selected PDFs through a private stdin pipe before saving a managed copy in the existing library. Opening a managed PDF extracts its text again and labels the preview with original page numbers. The development worker uses pinned pypdf 7.2.0 with strict parsing and reduced parser limits. It applies a 20 MB input limit, a 200-page limit, a 100,000-character extraction limit and a 10-second parser subprocess timeout. Encrypted PDFs and PDFs without extractable text return errors. OCR and OS resource isolation remain pending. Python unit discovery, Ruff lint and Ruff format checks exited 0. Tests use synthetic PDF fixtures only.

Windows verification: `npm run tauri -- build --debug --no-bundle` and `./scripts/native-smoke.ps1 -Pdf` exited 0. The smoke creates a unique synthetic fixture, selects it in the test process's Common Item Dialog, checks page 2, restarts AMIGO, and reopens the managed copy. It removes its generated original and managed copy at the end.

Files can search one selected managed copy for a case-insensitive literal phrase. The local worker normalizes whitespace and returns up to three excerpts. PDF references preserve original page numbers. There are no cross-file queries, indexes, model calls or fabricated answers in the extractive flow. Removing the search feature requires no migration.

Ask this file selects bounded source excerpts that contain every substantive query term. It presents quotations with citations and abstains when no excerpt qualifies. The synthetic evaluation uses 10 small documents with one distractor passage, three known questions and one unknown per document. This measures exact evidence recovery on the curated cases. It does not measure paraphrase or general model-answer quality. The instruction-like fixture is returned as literal text. Document content is never passed to a model or an executable capability in this flow.

Files asks for confirmation before deleting a managed copy. Rust resolves the opaque ID inside the library and removes that file. The app clears that copy's preview and computed evidence. Subsequent retrieval cannot resolve the ID. Deletion frees a library slot and is permanent through the app. It does not physically erase data on the storage device.

## G2.5 verification checkpoint (4–5 December 2026)

Baseline `d447d55d62052702687ccfcc4a1fc1363aa9f96c`: [Windows and Ubuntu CI](https://github.com/IamBlackShifu/amigo/actions/runs/47056699348) passed, including native compilation. [CodeQL](https://github.com/IamBlackShifu/amigo/actions/runs/47056699238) passed; formal G1 security review remains open. Dependency review was skipped on the push run. On 4 December an independent Python 3.12.16 checkout initially failed PDF tests with preinstalled pypdf 6.21.4 (missing `xref_rebuild_maximum_entries`). Installing the exact requirements lock into a venv resolved this; all 17 tests passed. No application dependencies changed. Native Linux runtime/vault, live provider compatibility, full grounded-answer/injection acceptance and encryption remain outstanding. No sensitive data or paid calls used.

### Next increment: bounded multi-turn chat (proposed, not implemented)

- Introduce a versioned request contract with ordered user/assistant messages; reject unknown roles, extra fields, invalid order, empty final user message, and oversized UTF-8 payloads at the Rust boundary. Retain the current 4096-byte total content budget initially and cap turn count. Update TypeScript/schema/native transport together.
- Start with explicit local-only history inclusion, keeping prior provider/model changes, cancelled/failed/denied exchanges and memory-enriched entries out of automatic history. Drop whole oldest pairs, never truncate the current user message silently. Clear context on conversation reset. Do not include historical context in cloud requests until exact native disclosure and immutable approval cover the complete payload.
- Preserve existing one-message behavior and deterministic Demo; no tool authority or persistence added by this increment. Test request bounds, Unicode byte boundaries, ordering, session reset, provider switching, cancellation, approval/replay and synthetic local wire payloads. T01–T03 and T05 regressions must remain green. Formal review remains an explicit blocker to security sign-off.
- Change areas: `contracts/chat.schema.json`, `crates/chat-runtime/src/policy.rs`, `crates/chat-runtime/src/transport.rs`, `apps/desktop/src/chat.ts`, `apps/desktop/src/ChatPanel.tsx`, worker protocol and associated fixtures/tests. No migration until persistent conversations are approved for implementation. Rollback by reverting the isolated feature commit before any persistence changes.

G2.6 increment A (6 December 2026): implemented isolated `historyContext.ts` selector and five synthetic unit tests. Local Ollama opt-in only; at most five contiguous completed pairs, aggregate 4096 UTF-8 content bytes, no cross-provider/model or memory-enriched history. No transport/UI wiring yet, so runtime behavior and cloud disclosure remain unchanged. Node 24.22.3: `npm test` (7 passed), `npm run typecheck` and `npm run build` all exit 0. Rust/native integration and formal review remain pending; revert this commit to remove the isolated helper and tests. Remote branch creation still returns 403; local commits are not remote CI evidence.

### G2.6A remote verification — 7 December 2026

[PR #1](https://github.com/IamBlackShifu/amigo/pull/1) publishes the two previously local commits; remote head `aef4bf328075f67aa24509984fd65b7f91b2d135` has the same Git tree as the tested local head. [Push verification](https://github.com/IamBlackShifu/amigo/actions/runs/47654276271) and [CodeQL](https://github.com/IamBlackShifu/amigo/actions/runs/47654288767) passed. The [PR verification workflow](https://github.com/IamBlackShifu/amigo/actions/runs/47654288762) failed overall: both Windows and Ubuntu core jobs passed, but dependency review reported that the repository does not support dependency review and requested enabling the dependency graph. No dependency manifests or lockfiles changed in this PR. This is not evidence that dependencies are vulnerability-free.

Owner action: review repository Settings > security analysis and enable Dependency graph if available and approved, then rerun the failing PR workflow. If unsupported, agree on an equivalent dependency review control before integration. Do not disable or weaken the required job to obtain a green status. Formal G1 security review remains outstanding. G2.6B contract/transport implementation is deferred until the failing gate is reconciled. No runtime changes in this checkpoint; rollback is reverting this documentation commit.

### G2.6B contract increment — 8 December 2026

Owner enabled dependency graph; [PR verification retry](https://github.com/IamBlackShifu/amigo/actions/runs/47764831855) passed including dependency review. Owner merged the previous work into develop (`f56fb3d`) and main (`ddca3e7`). New feature branch starts from develop. Added isolated `contracts/chat-v2.schema.json` and `contracts/chat-v2.ts`: local Ollama only, explicit version 2, no additional fields, alternating user/assistant pairs ending in user, maximum 11 messages and aggregate 4096 UTF-8 content bytes. Four new synthetic tests cover structure, authority fields, provider isolation, role order, byte bounds and selector compatibility. Existing V1 contract stays unchanged. No UI, IPC or provider transport uses V2 yet; Rust must independently enforce the contract before enabling it. Node tests (11 passed), typecheck and frontend build exited 0. Formal G1 security review and native runtime testing remain outstanding. No dependencies or migration changes; rollback by reverting this feature commit.

### G2.6C increment A — 9 December 2026

PR #3's previous head passed hosted push and PR workflows including dependency review. Added an isolated Rust V2 validator and 17 shared synthetic fixtures consumed by TypeScript and Rust, plus native UTF-8 boundary test. Rejects unknown fields/roles, nonlocal providers, invalid model names, invalid sequence, blank content and aggregate overflow; whitespace rules align with JavaScript trim. Existing V1 IPC/transport unchanged. Local isolated Rust 1.92.0 toolchain: workspace tests 15 passed, 2 ignored (environment-specific), Clippy with -D warnings passed; Node tests 12 passed and typecheck passed. No model requests, new dependencies or migrations. Native command/transport wiring, formal G1 review and actual desktop runtime remain pending. Rollback by reverting the isolated increment.

### G2.6D increment A — 10 December 2026

Previous PR #3 head `82fac75` passed all hosted push and PR workflows. Added `ollama_body` in `crates/chat-runtime/src/chat_v2.rs`: revalidates V2 before building the exact ordered local Ollama JSON payload, retains the existing output token cap, omits authority/tool fields. Two native tests cover exact payload and rejection of invalid provider/model/UTF-8 limits. Rust 1.92.0 workspace tests: 17 passed, two environment-specific ignored; Clippy strict and formatting passed; Node tests 12 passed and typecheck passed. No live provider calls, new dependencies, or migrations. This is a payload builder only; native IPC, ticket lifecycle, actual transport and UI wiring remain pending, as does formal G1 review. Rollback: revert this isolated commit.

### G2.6D increment B — 11 December 2026

Previous PR #3 head `ca2bff8` passed hosted push and PR workflows. Added local-only V2 proposal/begin methods to the existing Rust Session policy: immutable cloned request, 60-second single-use ticket, cross-version pending replacement, shared active slot and cancellation identity, denial and offline-mode revocation. Three new native tests cover invalid provider, replay, wrong ID, expiry, revocation and busy state. Rust 1.92 workspace tests 20 passed, two environment-specific ignored; Clippy strict, formatting and Node tests (12 passed) succeeded. No dependencies, migrations or provider calls. V2 is not yet wired to Runtime, native IPC, transport or UI; formal G1 review remains open. Rollback: revert this isolated commit.

### G2.6E Rust runtime and local transport — 12 December 2026

PR #3 at `7e59104` passed hosted verification and source analysis. The Rust runtime now consumes V2 tickets and streams structured messages through the fixed loopback Ollama endpoint. It shares the existing single-request slot, cancellation, timeout, terminal events and audit handling. A synthetic loopback test checks the exact ordered JSON request, absence of authorization headers and streamed response. Rust workspace tests passed (21 passed, two environment-specific tests ignored), along with strict Clippy, formatting and Git whitespace checks. Desktop commands and UI integration still need implementation and verification. Live Ollama compatibility and formal G1 review remain open. Revert this commit to roll back the runtime integration.

### G2.6E verification checkpoint — 13 December 2026

[PR #3](https://github.com/IamBlackShifu/amigo/pull/3) runtime head `6a5aa54a2a2c73b05a6b2c107d2247f6b815f61d` is five commits ahead of develop (`f56fb3d`) with no divergence. [PR verification](https://github.com/IamBlackShifu/amigo/actions/runs/48943049249) passed dependency review, native desktop compilation and native consent tests on Windows and Ubuntu. [Source analysis](https://github.com/IamBlackShifu/amigo/actions/runs/48943049181) and [push verification](https://github.com/IamBlackShifu/amigo/actions/runs/48943044010) also passed. These runs cover the existing desktop commands and Rust runtime. There is no V2 desktop command or UI path at this head.

Formal G1 security review, Linux desktop runtime and vault checks, and live provider compatibility remain open. G2 still needs end-to-end grounded-answer and injection-resistance evidence (T06–T07) and index deletion evidence (T12). The Windows managed-copy deletion check covers the files currently stored by the app. Local GTK 3 and WebKitGTK 4.1 development libraries were unavailable for desktop IPC verification.

Next increment: expose the typed V2 prepare/run path to the existing local main webview. Verify that invalid requests and V1/V2 ticket mismatches fail before dispatch, cancellation shares the existing active slot, and V1 confirmation and provider switching still satisfy T01–T03. Exercise the new command path with synthetic loopback data before wiring the opt-in UI. Revert this documentation commit to roll back the checkpoint.

### G2.6E runtime regression — 14 December 2026

PR verification and source analysis passed on `44196c2`. A synthetic Rust runtime test now verifies that V1 and V2 run entry points reject each other's tickets before dispatch, leaving the V2 ticket usable by its matching entry point. Workspace tests, strict Clippy and formatting passed. Desktop IPC remains pending native verification. The formal G1 review and the G2 acceptance gaps above remain open.

### G2.6E request cleanup — 16 December 2026

Rust releases the shared chat slot when an in-flight request future is dropped. A synthetic regression test covers release and subsequent preparation. Workspace tests, strict Clippy and formatting passed. V2 desktop IPC still requires native build and command-path testing. Formal G1 review remains open.

### G2.6E worker regression — 17 December 2026

The native build, consent, dependency review and source analysis workflows passed at `5632bc9`. The existing Rust/Python integration test now drops an in-flight request after a synthetic first token and verifies that the next request can prepare. The test passed locally with the Python virtual environment. Desktop V2 command verification still requires a Tauri build environment.

### G2.6F desktop command wiring — 21 December 2026

The local main webview can now prepare and run typed V2 chat through the existing Rust runtime and channel events. It uses the existing shared cancel command. The opt-in UI and end-to-end webview invocation smoke test are pending. A workspace-local Debian development sysroot and the host runtime libraries enabled the Linux desktop build. Rust workspace tests passed (23 passed, two ignored), and the desktop crate tests passed (three passed, one ignored). Formal G1 security review and Linux vault runtime evidence remain open.

### G2.6F desktop permission manifest — 22 December 2026

Added both V2 commands to the Tauri application manifest so their per-command permissions are generated alongside the existing main-webview chat permission. Verified the generated allow and deny entries and local main capability. Linux native build and desktop tests passed (three passed, one ignored). The real webview invocation smoke test remains pending.

### G2.6F desktop invocation regression — 23 December 2026

Tauri's mock webview invokes the V2 prepare command using the generated application context and capability. It verifies successful Ollama preparation and rejects a cloud provider before transport. Linux desktop tests passed (four passed, one ignored). Graphical webview streaming and cancellation remain pending.

### G2.6F integration checkpoint — 27 December 2026

The owner integrated [PR #3](https://github.com/IamBlackShifu/amigo/pull/3) into develop. The new baseline is [`3e1c25b`](https://github.com/IamBlackShifu/amigo/commit/3e1c25be1336ef2b025171a272f58f3ede542193). Windows and Ubuntu [push verification](https://github.com/IamBlackShifu/amigo/actions/runs/52060442744) and [source analysis](https://github.com/IamBlackShifu/amigo/actions/runs/52060442860) passed. Dependency review passed on PR #3 and was skipped on the push. The Linux desktop test suite also passed locally with four passed and one ignored using the equivalent source tree.

The remaining desktop acceptance check is to stream a synthetic Ollama response through a graphical webview, cancel after partial output, and verify that a subsequent request succeeds. The current workspace denies the Unix listener required by the virtual display. Formal G1 review and Linux vault verification remain open. This checkpoint changes documentation only and can be reverted independently.
