# ADR 0002: Rust authority boundary

Status: accepted.

Rust owns deterministic policy. G0 validates a bounded action envelope and denies every action; the execution allowlist is empty. `demo.noop` is a recognized test proposal, not an executable tool. Identity and approval fields supplied by callers are rejected. Every call returns a redacted audit event; the demo broker returns each event to its caller without durable retention. Durable audit storage, approval binding and process isolation remain future work.

Alternative: trusting model claims would conflate proposals with authority. The Python service and UI therefore cannot grant permissions. The broker has no shell, network or file execution dependencies. Library separation alone is not an OS sandbox.

