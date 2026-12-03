"""Private, one-request development memory worker."""

import json
import sqlite3
import sys
from contextlib import closing
from dataclasses import asdict
from pathlib import Path

from amigo.memory import MemoryStore

MIGRATIONS = Path(__file__).resolve().parents[2] / "migrations"


def run(database: Path, operation: str, fields: list[str]):
    arity = {"search": 1, "save": 2, "edit": 3, "delete": 1}
    if arity.get(operation) != len(fields):
        raise ValueError("Invalid memory operation")
    database.parent.mkdir(parents=True, exist_ok=True)
    with closing(sqlite3.connect(database)) as connection:
        connection.execute("PRAGMA foreign_keys = ON")
        connection.execute("BEGIN IMMEDIATE")
        with connection:
            for version, name in enumerate(("initial", "explicit_memory"), 1):
                exists = connection.execute(
                    "SELECT 1 FROM sqlite_master WHERE name = 'schema_migrations'"
                ).fetchone()
                if (
                    exists
                    and connection.execute(
                        "SELECT 1 FROM schema_migrations WHERE version = ?", (version,)
                    ).fetchone()
                ):
                    continue
                sql = (MIGRATIONS / f"{version:04d}_{name}.sql").read_text(encoding="utf-8")
                body = sql.split("BEGIN IMMEDIATE;", 1)[1].rsplit("COMMIT;", 1)[0]
                for statement in body.split(";"):
                    if statement.strip():
                        connection.execute(statement)
            connection.execute(
                "INSERT OR IGNORE INTO profiles (id, timezone) VALUES ('desktop', 'UTC')"
            )
        store = MemoryStore(connection, "desktop")
        if operation == "search":
            return [asdict(memory) for memory in store.search(fields[0])]
        if operation == "save":
            return asdict(store.save(*fields))
        if operation == "edit":
            return store.edit(*fields)
        return store.delete(fields[0])


if __name__ == "__main__":
    try:
        db, action = sys.argv[1:]
        payload = sys.stdin.buffer.read(18001)
        if len(payload) > 18000:
            raise ValueError("Memory input too large")
        values = payload.decode("utf-8").split("\0")
        print(json.dumps(run(Path(db), action, values)))
    except (ValueError, IndexError, TypeError, OSError, sqlite3.Error):
        sys.exit(1)
