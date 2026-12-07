# ADR 0001: local storage

Status: accepted for G0 development, not production storage approval.

G2 adds migration `0002_explicit_memory.sql` for development facts scoped to an existing profile. Each fact carries a user-supplied source label. Search reads current rows directly with literal substring matching and ASCII case folding, so there is no derived index to synchronize. The file-backed test uses a temporary synthetic database. Migration 2 preserves existing profile and audit rows. If rollback is needed for a database with data, restore a verified pre-migration backup and account for changes made after that backup.

The desktop applies pending migrations in a transaction on first use. Rust selects `development-memory.sqlite` in the app-local data directory, validates the operation and field lengths, and passes fact text to the fixed Python worker over stdin. The worker selects the desktop profile. The browser preview has no storage access. This SQLite file is unencrypted and intended for synthetic facts.

Desktop Chat accepts an optional, single-message memory search for Demo or local Ollama. It searches current rows at submit time, adds up to five source-labeled records as JSON data, and rejects a combined prompt over the existing 4 KiB request limit. A no-match search sends the original prompt. OpenAI has no automatic memory lookup. Earlier session entries may still display evidence already used in earlier requests.

Use SQLite migrations and in-memory synthetic test databases. Avoid a database server for a single-user desktop. FTS and encrypted persistent storage are deferred; SQLCipher plus OS-vault key storage needs a compatibility review covering journals, indexes, backups and temporary files. Plain SQLite is not approved for sensitive pilot data. Roll back G0 by discarding the disposable test database; never apply that procedure to future user databases.

