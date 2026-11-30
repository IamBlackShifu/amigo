# 01 | Product requirements
## Vision
One companion that remembers, reasons, anticipates and acts within user-defined limits. Sentinel is always present as a policy boundary, not a second chatbot. The user owns their data and can inspect, revoke and delete it. AMIGO is useful even without the future OS.

## Target users and jobs
- Individuals: remember commitments, search personal information, plan days, detect suspicious content.
- Professionals: summarize documents, prepare drafts, manage tasks and workspaces.
- Technically inclined users: connect local models and inspect security decisions.
Initial persona: one desktop user, not an enterprise administrator. English first; localization-ready, including future Shona support.

## Requirements
| ID | Requirement | Release |
|---|---|---|
| P01 | Streaming chat, cancel, history, provider selection | MVP |
| P02 | Explicit memory save, inspect, edit, delete, source-linked recall | MVP |
| P03 | User-selected text/PDF files, local indexing and evidence-linked answers | MVP |
| P04 | Local reminders, daily briefing, missed-event handling | MVP |
| P05 | Sentinel suspicious message/URL assessment without automatically opening links | MVP |
| P06 | Action approval, policy enforcement and audit viewer | MVP |
| P07 | Push-to-talk voice with visible indicator | Next |
| P08 | Email/calendar read access and approved writes | Next |
| P09 | MCP connectors, capability review and isolation | Next |
| P10 | Device diagnostics and workspace orchestration | Later |
| P11 | Encrypted cross-device sync and mobile | Later |
| P12 | Native Linux desktop integration | OS track |

## Non-goals for MVP
No autonomous payments, shell access, arbitrary web browsing, background screen capture, always-on microphone, kernel driver, malware removal, multi-user cloud or custom distro. No claims of guaranteed threat detection. Voice and connectors intentionally follow a working secure core.

## Success measures (proposed targets)
20 representative tasks: at least 18 completed correctly with evidence when appropriate; 0 unauthorized tool effects in security suite; all memory deletions removed from active retrieval; reminders survive restart; clean install and offline demo on Windows and Linux. Track p50/p95 latency, provider cost and failure rate without collecting content telemetry by default. Validate targets with pilot users before public launch.
