import json
import sqlite3
import subprocess
import sys
import unittest
from contextlib import closing
from pathlib import Path
from tempfile import TemporaryDirectory

from amigo.memory import MemoryStore

MIGRATIONS = Path(__file__).resolve().parents[3] / "migrations"


class MemoryTests(unittest.TestCase):
    def test_private_worker_persists_between_processes(self):
        worker = MIGRATIONS.parent / "services/intelligence/memory_worker.py"
        with TemporaryDirectory() as directory:
            database = Path(directory) / "profile" / "memory.sqlite"

            def request(operation: str, *fields: str):
                result = subprocess.run(
                    [sys.executable, str(worker), str(database), operation],
                    input="\0".join(fields).encode("utf-8"),
                    capture_output=True,
                    timeout=10,
                )
                self.assertEqual(result.returncode, 0)
                return json.loads(result.stdout)

            fact = request("save", "Synthetic test orbit", "Fixture A")
            self.assertEqual(request("search", "orbit"), [fact])
            self.assertTrue(request("delete", fact["id"]))
            self.assertEqual(request("search", "orbit"), [])
            invalid = subprocess.run(
                [sys.executable, str(worker), str(database), "unknown"],
                input=b"synthetic",
                capture_output=True,
                timeout=10,
            )
            self.assertEqual(invalid.returncode, 1)
            self.assertEqual(invalid.stdout, b"")

    def test_restart_provenance_edit_deletion_and_profile_scope(self):
        with TemporaryDirectory() as directory:
            database = Path(directory) / "synthetic.sqlite"
            with closing(sqlite3.connect(database)) as connection:
                connection.executescript((MIGRATIONS / "0001_initial.sql").read_text())
                with connection:
                    connection.executemany(
                        "INSERT INTO profiles (id, timezone) VALUES (?, 'UTC')",
                        [("alpha",), ("beta",)],
                    )
                connection.executescript((MIGRATIONS / "0002_explicit_memory.sql").read_text())
                memory = MemoryStore(connection, "alpha").save("Solar badge", "Fixture A")

            with closing(sqlite3.connect(database)) as connection:
                connection.execute("PRAGMA foreign_keys = ON")
                alpha = MemoryStore(connection, "alpha")
                beta = MemoryStore(connection, "beta")
                self.assertEqual(alpha.search("solar"), [memory])
                self.assertEqual(beta.search("solar"), [])
                self.assertFalse(beta.edit(memory.id, "Wrong", "Fixture B"))
                self.assertFalse(beta.delete(memory.id))
                self.assertTrue(alpha.edit(memory.id, "Lunar badge", "Fixture C"))
                self.assertEqual(alpha.search("solar"), [])
                self.assertEqual(alpha.search("lunar")[0].source, "Fixture C")
                self.assertEqual(alpha.search("%"), [])
                self.assertTrue(alpha.delete(memory.id))
                self.assertFalse(alpha.delete(memory.id))
                self.assertEqual(alpha.search("lunar"), [])
                with self.assertRaises(ValueError):
                    alpha.save(" ", "Fixture A")
                with self.assertRaises(ValueError):
                    alpha.save("x" * 4097, "Fixture A")
                with self.assertRaises(sqlite3.IntegrityError):
                    MemoryStore(connection, "missing").save("Synthetic fact", "Fixture A")
