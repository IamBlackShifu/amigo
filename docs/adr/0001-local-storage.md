# ADR 0001: local storage

Status: accepted for G0 development, not production storage approval.

Use SQLite migrations and in-memory synthetic test databases. Avoid a database server for a single-user desktop. FTS and encrypted persistent storage are deferred; SQLCipher plus OS-vault key storage needs a compatibility review covering journals, indexes, backups and temporary files. Plain SQLite is not approved for sensitive pilot data. Roll back G0 by discarding the disposable test database; never apply that procedure to future user databases.

