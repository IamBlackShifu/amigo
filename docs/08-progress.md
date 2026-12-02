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

G1 is not represented as fully closed while formal security review is blocked. No G2 work has started. Encryption, OS isolation, persistent history/audit and production packaging remain future work.
