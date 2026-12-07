# AGENTS.md

## Repository scope

- Implement one development gate at a time. Do not add G1+ behavior without explicit owner approval.
- Treat `CODEX.md` and `docs/01-product.md` through `docs/07-roadmap.md` as the engineering baseline.
- Preserve existing work and unrelated files. Work on a feature branch; do not push or commit directly to `main`.

## Security invariants

- Never execute arbitrary model output or imported text.
- Default to deny. Only typed, versioned capabilities may be proposed, and every action must remain behind the Sentinel/Rust policy boundary.
- Broker identity, approval, capability, argument hash, expiry, nonce and policy revision must be derived or validated by trusted code, never caller-supplied fields.
- G0 has no executable capabilities. Do not add shell, unrestricted filesystem, network, payment, capture or elevated tools.
- Synthetic data only in tests. Never place secrets, personal files or real credentials in fixtures, logs, migrations or audit events.
- No silent cloud fallback. Provider destination and data disclosure must be visible and explicit.

## Engineering conventions

- Prefer small, testable modules and existing patterns. Keep UI, provider, broker and platform concerns independent.
- Use JSON Schema 1 for action contracts and keep Rust, Python and TypeScript validation behavior aligned.
- SQLite changes require migrations. G0 migration testing uses an in-memory database only.
- Keep native desktop capabilities empty until a later gate has reviewed OS permissions and isolation.
- Add a focused positive and negative test for behavior changes, including malformed input and replay cases where authority is involved.
- Do not claim encryption, process isolation, endpoint protection or native desktop verification beyond the evidence in the repository.

## Commands

Run from the repository root:

```powershell
npm ci --ignore-scripts
npm run typecheck
npm test
npm run build
npm run test:ui
cargo fmt --all -- --check
cargo clippy --workspace --locked -- -D warnings
cargo test --workspace --locked
./.venv/Scripts/python.exe -m ruff check services/intelligence
./.venv/Scripts/python.exe -m ruff format --check services/intelligence
./node_modules/.bin/pyright.cmd --project services/intelligence --pythonpath .venv/Scripts/python.exe
$env:PYTHONPATH=(Get-Location).Path + "\services\intelligence"
./.venv/Scripts/python.exe -m unittest discover -s services/intelligence/tests -v
```

## Documentation

- Update directly related ADRs and development documentation with implementation and limitation changes.
- Keep `docs/08-progress.md` current during gate work.
- Final gate reports must state executed commands, exit status, known limitations and acceptance evidence. Never infer an unexecuted result.
