# Codex implementation brief — AMIGO + Sentinel
Act as a senior cross-platform desktop engineer and security architect. Read README.md and every file under docs/ before writing code. Product owner: ILOC. Build AMIGO first, Sentinel policy from day one; future Linux OS is explicitly out of scope. Do not build the entire roadmap in one pass.

## First task: G0 only
1. Inspect repository, existing conventions, toolchains and git status. Preserve existing work; never overwrite unrelated files. If empty, scaffold proposed monorepo. Record detected OS/tool versions and blockers. Do not assume external credentials or install system-wide packages without permission.
2. Create ADRs for local-first storage, Rust broker trust boundary, provider abstraction, IPC and Windows/Linux portability. Record security limitations and distinguish design from enforcement.
3. Scaffold Tauri/React/TypeScript shell with navigation, provider/local status, Sentinel status truthful to actual implementation. Use accessible UI and mock data labeled demo.
4. Scaffold unprivileged Python service with typed request/response schemas, fake streaming model provider and cancellation interface. No real cloud requests in default mode. Define capability/action JSON schemas and generated or validated cross-language types.
5. Scaffold Rust policy library and broker with deny-by-default rules, explicit schema validation, tests rejecting unknown actions and forged approvals. No shell capability, no elevated process, no filesystem or network tools. Demonstrate policy decisions with synthetic data only. Do not claim full isolation until tested.
6. Add migration scaffolding and test-only local database. Add .gitignore, example config without secrets, lockfiles, CI for lint/typecheck/unit tests on Windows/Linux, integration smoke tests and security scanning where supported. Add run/build instructions based on actual commands.
7. Run checks available in environment; report command, exit status and relevant results. If environment lacks GUI/toolchain, state exact missing dependency; do not mark unrun checks passed. Stop after G0 and provide review summary.

## Engineering rules for every gate
- Never execute arbitrary commands originating from model or document content. Model outputs are proposals, not authority.
- Deny by default; typed capability allowlist; immutable approval binding; audit every action outcome; never log secrets.
- No network by default; no silent fallback to cloud; provider destinations and data disclosure visible. Keep secrets in OS vault; do not invent production encryption or sandbox claims.
- Use latest compatible stable packages only after checking official docs and licenses; pin exact resolved dependencies and commit lockfiles. Avoid unnecessary frameworks. Prefer small, testable components.
- Do not add Redis/PostgreSQL/Neo4j/LangGraph until an ADR justifies it. No remote MCP servers until G6; no broad native privileges or OS distribution until G8.
- Never send real personal files, credentials or telemetry in tests. Use synthetic fixtures. Avoid live provider costs unless explicitly authorized.
- Each subsequent gate requires separate implementation instruction, tests mapped to docs/06-mvp.md, migration/rollback guidance, updated docs and security review. Do not skip failing gates.

## G0 acceptance
Desktop shell runs or build blocker documented; fake provider deterministic streaming; contract tests pass where run; unknown/forged tool requests denied; no default outbound calls; fresh clone setup documented; no secret in repository; no unsupported claims. Output changed file tree, design decisions, commands and results, remaining risks and next recommended gate. Do not claim production readiness.
