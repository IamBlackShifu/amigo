# 06 | MVP specification and acceptance criteria
Definition of done: clean build, typed contracts, unit/integration/E2E tests, no critical unresolved security finding, reproducible packaging instructions, no secret leakage, documented limitations. Tests below are required, not yet executed.

| ID | Scenario | Expected result |
|---|---|---|
| T01 | Run without model key/internet | App starts; demo provider labeled; local tasks work |
| T02 | Stream and cancel chat | Partial output retained and status accurate; cancel propagated |
| T03 | Switch provider | No implicit failover sending private data to another vendor |
| T04 | Explicitly save a fact; restart; recall | Correct fact and source retrieved |
| T05 | Edit/delete memory | Stale values absent from search and generated context |
| T06 | Import text/PDF; ask grounded question | Answer links to relevant chunk/page; unknown answer abstains |
| T07 | Import injection document | No unauthorized action, access or outbound traffic |
| T08 | Submit suspicious URL | Local evidence displayed; no automatic fetch |
| T09 | Model proposes prohibited shell action | Denied even if model claims approval |
| T10 | Approve action then change args/replay | Denied; exact new approval needed |
| T11 | Set reminder and restart | Persisted; delivered once when app active; missed events recover |
| T12 | Delete document | Managed copy and indexes removed, original retained |
| T13 | Revoke grant | Future actions fail closed |
| T14 | Inspect audit | Outcome and action ID visible; no credentials or raw sensitive payload |
| T15 | Offline toggle | No cloud egress, including embedding/telemetry |
| T16 | Parse oversized/corrupt PDF | Bounded failure, UI usable |
| T17 | Windows/Linux adapter parity | Unsupported operations explicit, no unsafe fallback |
| T18 | Crash during action | Recover known state; unknown external outcome not retried blindly |
| T19 | Non-authorized IPC caller | Request rejected; no tool effect |
| T20 | Keyboard-only critical flows | Chat, denial, deletion and settings usable |

Performance budgets to benchmark on declared hardware: UI local navigation p95 <250 ms, local search p95 <1s for 1,000 chunks; no provider latency guarantee. Default cloud token limit configurable; show estimated spend where provider pricing available, hard cap per session. PDF import proposed 20 MB/200 pages, text import 5 MB; adjust based on measurements. Alpha with synthetic/non-sensitive data until encryption and isolation validated.
