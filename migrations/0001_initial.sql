-- Synthetic/test database only. Production encryption remains a G5 blocker.
PRAGMA foreign_keys = ON;
BEGIN IMMEDIATE;
CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY);
CREATE TABLE profiles (
    id TEXT PRIMARY KEY,
    locale TEXT NOT NULL DEFAULT 'en',
    timezone TEXT NOT NULL
);
CREATE TABLE audit_events (
    id INTEGER PRIMARY KEY,
    request_id TEXT,
    event_type TEXT NOT NULL CHECK(event_type = 'action_denied'),
    outcome TEXT NOT NULL CHECK(outcome = 'denied'),
    reason_code TEXT NOT NULL,
    policy_version INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
INSERT INTO schema_migrations VALUES (1);
COMMIT;

