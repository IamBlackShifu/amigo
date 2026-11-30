# 07 | Roadmap and delivery gates
Sequence, not promised calendar dates. Estimates depend on team capacity and platform testing.

| Gate | Deliverable | Exit evidence |
|---|---|---|
| G0 | Repository, ADRs, CI, threat model, contracts, mock provider | Windows/Linux CI or documented local equivalents; smoke test |
| G1 | Desktop chat, vault, provider adapter, cancellation | T01–03; no hidden cloud egress |
| G2 | Memory, files, citations | T04–07, T12, T16; deletion and retrieval evaluation |
| G3 | Sentinel, Rust broker, approval UI, audit | T08–10, T13–15, T19; negative tests |
| G4 | Durable reminders, briefing, accessibility, packaging | T11, T17–18, T20; release candidate checklist |
| G5 | Pilot hardening | Encryption/sandbox evidence, signed releases, cost and usability review |
| G6 | Voice, email/calendar, curated MCP | Connector scopes, revocation, threat tests per integration |
| G7 | Native desktop diagnostics and workflow tools | OS contract conformance, narrow elevated operations review |
| G8 | Linux distribution prototype | VM boot/install/update/rollback, signed image, recovery without AI |

Security skeleton and deny-by-default broker must exist at G0, not first introduced at G3. G3 adds user-facing security assessment and approval workflows. Any action introduced earlier requires policy tests immediately.

## OS decision gate
Only start distribution engineering after AMIGO runs reliably on existing Linux, packages independently, and platform contracts are stable. Compare Fedora Atomic and Debian for hardware, update/rollback, desktop integration, secure boot, packaging, maintenance and licenses. Prototype in VM, not primary workstation. No custom kernel or elevated AI daemon. Plan security update SLA and recovery path before any public ISO.

## Open decisions
Commercial license, trademark/name clearance, deployment and provider budget, target hardware, encryption implementation, sandbox feasibility across platforms, telemetry opt-in, pilot population, voice stack and distro base. Assign owners before production. Keep architecture decisions in numbered ADRs with context, alternatives and consequences.
