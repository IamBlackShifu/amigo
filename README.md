# AMIGO by ILOC | Engineering blueprint v0.1
Updated 1 December 2026 · G0 foundation and G1 chat

AMIGO is a local-first personal intelligence companion; Sentinel is its independent security and policy layer. ILOC OS is a future Linux distribution, not a prerequisite. The initial target is a single-user Windows 11 desktop with Linux compatibility tested from the outset.

## Read order
1. docs/01-product.md — product requirements
2. docs/02-architecture.md — technical design and OS contract
3. docs/03-security.md — threat model and controls
4. docs/04-memory.md — storage and retrieval
5. docs/05-ux.md — interaction design
6. docs/06-mvp.md — functional scope and acceptance tests
7. docs/07-roadmap.md — delivery gates
8. CODEX.md — implementation instructions

Copy this directory into a new repository (or reconcile with an existing one), then give Codex CODEX.md and the docs. Implement one gate at a time. No application code has been built or tested in this package. Decisions are proposed, not irrevocable. No cloud account, repository or external service has been created.

## Current implementation

The paragraph above describes the original blueprint package. G0 now has a development scaffold with a local demo UI, Python service tests, and a deny-by-default Rust broker. See [milestones](docs/08-progress.md) and [setup, checks and limitations](docs/09-development.md). G1 now builds and runs on Windows with a native Python-worker chat path, explicit provider selection and OS-vault credentials. See [G1 evidence and remaining review limits](docs/11-g1-implementation.md). No production-readiness claim is made.
