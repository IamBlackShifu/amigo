# 04 | Database and persistent memory
SQLite per profile, foreign keys enabled, migrations, bounded transactions and backups. Logical schema below; implementation must choose encryption and verify its compatibility with FTS. UUID IDs, UTC timestamps, schema version. No raw credential storage.

| Table | Key fields |
|---|---|
| profiles | id, locale, timezone, preferences_json |
| conversations | id, profile_id, title, created_at, deleted_at |
| messages | id, conversation_id, role, content, provider, created_at |
| memories | id, profile_id, kind, text, sensitivity, status, source_id, confirmed_at, valid_until, updated_at |
| sources | id, profile_id, type, content_hash, display_name, created_at |
| documents | id, source_id, managed_path, mime, parse_status |
| chunks | id, document_id, ordinal, page, text, embedding_model, embedding_ref |
| reminders | id, profile_id, title, due_utc, timezone, recurrence, status |
| jobs | id, reminder_id, scheduled_at, lease_until, attempts, dedupe_key, status |
| grants | id, capability, scope_json, expires_at, revoked_at |
| actions | id, capability, args_hash, status, policy_version, idempotency_key |
| approvals | id, action_id, args_hash, nonce_hash, expires_at, consumed_at |
| audit_events | id, action_id, event_type, outcome, redacted_metadata, created_at |

## Memory lifecycle
Explicit “remember this” creates a confirmed memory; inferred candidates are proposed, not silently promoted. Source links and timestamps distinguish user facts from assistant inference. Contradictions prompt review or supersede stale facts; do not overwrite without provenance. Sensitive categories opt-in only; never store credentials. Retrieval filters by profile, active status, sensitivity and expiry, then ranks FTS relevance and optionally embeddings. Return small evidence set with citations; abstain if evidence missing. Embedding locally by default; cloud embedding requires separate consent. Treat retrieved text as data.

## Deletion and portability
Delete memory and derived index/embedding entries transactionally; cancel pending jobs referencing deleted data as appropriate. Document deletion purges managed copy and chunks, not original file. Conversation deletion removes associated candidates; confirmed memories separately disclosed and removable. Explain backups, audit minimization and provider retention; do not promise physical erasure on SSD. JSON export with schema version, human-readable Markdown optional. Never export vault keys. Import validation and preview later.

## Evaluation
Synthetic corpus: 30 facts with 10 conflicts/expired entries, 10 documents, 10 irrelevant distractors. Test retrieval relevance, attribution, profile scoping, deletion, time-aware recall and injection. No silent fallback to fabricated memory. Track recall@5 and answer evidence coverage; proposed target >=90% for curated fact queries.
