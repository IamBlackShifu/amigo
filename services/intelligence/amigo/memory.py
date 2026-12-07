"""SQLite storage for explicitly confirmed, synthetic development facts."""

import sqlite3
from dataclasses import dataclass
from uuid import uuid4


@dataclass(frozen=True)
class Memory:
    id: str
    text: str
    source: str


def _validated(value: str, limit: int) -> str:
    value = value.strip()
    if not value or len(value) > limit or "\0" in value:
        raise ValueError("Invalid memory field")
    return value


class MemoryStore:
    """Use a migrated connection and a profile selected by trusted application code."""

    def __init__(self, connection: sqlite3.Connection, profile_id: str):
        if not connection.execute("PRAGMA foreign_keys").fetchone()[0]:
            raise ValueError("Memory storage requires SQLite foreign keys")
        self.connection = connection
        self.profile_id = profile_id

    def save(self, text: str, source: str) -> Memory:
        memory = Memory(str(uuid4()), _validated(text, 4096), _validated(source, 256))
        with self.connection:
            self.connection.execute(
                "INSERT INTO memories (id, profile_id, text, source) VALUES (?, ?, ?, ?)",
                (memory.id, self.profile_id, memory.text, memory.source),
            )
        return memory

    def edit(self, memory_id: str, text: str, source: str) -> bool:
        text, source = _validated(text, 4096), _validated(source, 256)
        with self.connection:
            result = self.connection.execute(
                """UPDATE memories SET text = ?, source = ?,
                   updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                   WHERE profile_id = ? AND id = ?""",
                (text, source, self.profile_id, memory_id),
            )
        return result.rowcount == 1

    def delete(self, memory_id: str) -> bool:
        with self.connection:
            result = self.connection.execute(
                "DELETE FROM memories WHERE profile_id = ? AND id = ?",
                (self.profile_id, memory_id),
            )
        return result.rowcount == 1

    def search(self, query: str) -> list[Memory]:
        query = _validated(query, 256)
        rows = self.connection.execute(
            """SELECT id, text, source FROM memories
               WHERE profile_id = ? AND instr(lower(text), lower(?)) > 0
               ORDER BY updated_at DESC, id LIMIT 5""",
            (self.profile_id, query),
        )
        return [Memory(*row) for row in rows]
