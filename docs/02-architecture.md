# 02 | Technical architecture
## Proposed stack and rationale
Tauri 2 + React/TypeScript UI; Rust native bridge and trusted broker; Python/FastAPI unprivileged intelligence service; SQLite with migrations and FTS5 initially; optional embedding interface; local Ollama and one cloud provider behind a common adapter. Use a simple explicit workflow state machine before adding LangGraph. Defer PostgreSQL, Redis, Celery and Neo4j until actual multi-device or workload requirements justify them.

```mermaid
flowchart TD
 UI[Desktop UI] --> B[Rust trusted broker / policy]
 UI --> C[Unprivileged intelligence service via restricted IPC]
 C --> M[Model router]
 C --> R[Memory and retrieval]
 C --> B
 B --> S[Sentinel policy and audit]
 B --> A[Platform adapters]
 A --> W[Windows]
 A --> L[Linux]
 M --> Local[Local model]
 B --> E[Approved cloud egress proxy]
 M --> E
```
The diagram is logical: in production, intelligence service filesystem/network access must be restricted by OS controls, not simply by API convention. If adequate isolation cannot be demonstrated, disable external tools and label the build development-only. Do not expose a privileged HTTP server. Use authenticated local IPC or loopback with per-launch random secret, strict origin checks, no remote bind, and lifecycle ownership by the desktop. A loopback secret is not protection from same-user malware. Prefer named pipes/Unix sockets with OS ACLs for broker.

## Components and interfaces
- ModelProvider: stream(messages, allowed_schema, budget, cancellation); structured output validated before use; never execute model text.
- ContextEngine: classify sensitivity; retrieve bounded evidence; label external text untrusted; track provenance.
- ActionBroker: propose -> validate -> policy evaluate -> approval if required -> revalidate -> execute -> audit. Only typed allowlisted actions.
- Sentinel: deterministic rules plus optional advisory analysis; never grants authority based on model output.
- PlatformAdapter: capabilities(), system_summary(), notify(), open_approved_path(); typed results including unsupported. MVP implements system_summary and notify only; opening paths optional and user initiated.
- Scheduler: durable local jobs, UTC due instant plus IANA timezone, lease and deduplication; no promise of delivery while machine is off. Recover missed jobs on restart.

## Tool request contract
```json
{"request_id":"uuid","capability":"reminder.create","actor":"local-user","args":{"title":"Review report","due_at":"2026-12-01T08:00:00+02:00"},"purpose":"User requested reminder","schema_version":1}
```
Broker derives identity and risk itself; never trusts claimed actor, permission or risk from model. Approvals bind canonical arguments hash, actor, capability, expiry and policy revision; single-use nonce. Return structured result or denied/unsupported/error; idempotency keys for effects.

## Proposed repository
```
apps/desktop/             # Tauri / React
services/intelligence/   # Python API, model adapters, retrieval
crates/action-broker/    # Rust validation and execution
crates/sentinel-policy/  # Rust deterministic policies
crates/platform/         # Windows/Linux adapters
contracts/               # JSON Schema, generated types
migrations/              # SQLite schema
fixtures/                # synthetic data only
tests/                   # integration, adversarial, E2E
docs/                    # design, ADRs, threat model
os/README.md             # future distribution boundary
```

## API surface (version 1)
Chat stream/cancel; conversation CRUD; memory CRUD/export; document import/search/delete; reminder CRUD; actions propose/approve/deny/status; audit list; provider settings/test; health and capabilities. Validate inputs and cap sizes. All operations scoped to local profile; use standard error codes; secrets never in response. Contract tests cover Rust/Python/TS consistency.

## OS evolution
Package services independently of UI. Use versioned capability schemas, adapters and update channels. Future Linux services may use systemd user units, D-Bus, desktop portals, polkit for narrowly scoped elevated operations, SELinux/AppArmor and signed packages. Evaluate Fedora Atomic versus Debian using VM prototypes; no distro decision yet. No root agent with arbitrary command execution. OS updates and recovery stay deterministic and separate from AI.

## References checked 2026-11-25
- https://v2.tauri.app/security/capabilities/ — window/webview permissions; avoid overlapping capabilities.
- https://v2.tauri.app/develop/sidecar/ — packaging external binaries.
- https://github.com/langchain-ai/docs/blob/main/docs/src/oss/langgraph/overview.mdx — future durable orchestration candidate.
- https://www.fedoraproject.org/atomic-desktops/silverblue/ — atomic desktop candidate.
