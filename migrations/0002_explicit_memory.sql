PRAGMA foreign_keys = ON;
BEGIN IMMEDIATE;
CREATE TABLE memories (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
    text TEXT NOT NULL CHECK(length(text) BETWEEN 1 AND 4096),
    source TEXT NOT NULL CHECK(length(source) BETWEEN 1 AND 256),
    confirmed_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE INDEX memories_profile_recency ON memories(profile_id, updated_at DESC, id);
INSERT INTO schema_migrations VALUES (2);
COMMIT;
