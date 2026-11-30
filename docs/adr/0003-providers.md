# ADR 0003: explicit provider abstraction

Status: accepted for G0.

An asynchronous typed provider protocol emits delta and terminal events and accepts cancellation. The only implementation is deterministic `demo`; it ignores prompt content and performs no outbound requests. The UI has its own clearly labeled local preview stream until G1 connects the service. No automatic provider fallback exists. Real Ollama/cloud adapters require explicit destination disclosure, budgets, cancellation and policy checks in G1.

