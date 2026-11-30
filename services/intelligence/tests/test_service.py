import asyncio
import json
import sqlite3
import unittest
from pathlib import Path
from unittest.mock import patch

import httpx
from jsonschema import Draft7Validator
from pydantic import ValidationError

from amigo.app import create_app
from amigo.contracts import ActionRequest, ChatRequest, StreamEvent
from amigo.provider import DEMO_TEXT, DemoProvider

ROOT = Path(__file__).resolve().parents[3]
TOKEN = "synthetic-test-token-not-a-real-secret-0001"
REQUEST_ID = "00000000-0000-0000-0000-000000000001"


class ContractTests(unittest.TestCase):
    def test_shared_cases(self):
        schema = json.loads((ROOT / "contracts/action.schema.json").read_text())
        validator = Draft7Validator(schema)
        cases = json.loads((ROOT / "fixtures/action-cases.json").read_text())
        for case in cases:
            with self.subTest(case=case["name"]):
                self.assertEqual(validator.is_valid(case["request"]), case["valid"])
                try:
                    ActionRequest.model_validate(case["request"])
                    valid = True
                except ValidationError:
                    valid = False
                self.assertEqual(valid, case["valid"])

    def test_migration_and_audit_minimization(self):
        with sqlite3.connect(":memory:") as connection:
            connection.executescript((ROOT / "migrations/0001_initial.sql").read_text())
            self.assertEqual(connection.execute("PRAGMA foreign_keys").fetchone()[0], 1)
            self.assertEqual(
                connection.execute("SELECT version FROM schema_migrations").fetchone()[0], 1
            )
            columns = {row[1] for row in connection.execute("PRAGMA table_info(audit_events)")}
            self.assertFalse({"prompt", "args", "token"} & columns)


class AsyncTests(unittest.IsolatedAsyncioTestCase):
    async def test_deterministic_stream_and_partial_cancellation(self):
        request = ChatRequest(request_id=REQUEST_ID, prompt="Synthetic question")
        provider = DemoProvider()
        completed = [event async for event in provider.stream(request, asyncio.Event())]
        self.assertEqual("".join(event.text for event in completed).strip(), DEMO_TEXT)
        self.assertEqual(completed[-1].type, "completed")
        cancel = asyncio.Event()
        stream = provider.stream(request, cancel)
        first = await anext(stream)
        cancel.set()
        rest = [event async for event in stream]
        self.assertEqual(first.type, "delta")
        self.assertEqual([event.type for event in rest], ["cancelled"])

    async def test_http_cancellation_duplicate_and_cleanup(self):
        started = asyncio.Event()

        async def slow_stream(_self, payload, cancel):
            yield StreamEvent(request_id=payload.request_id, type="delta", text="Partial ")
            started.set()
            await cancel.wait()
            yield StreamEvent(request_id=payload.request_id, type="cancelled")

        with patch.object(DemoProvider, "stream", slow_stream):
            transport = httpx.ASGITransport(app=create_app(TOKEN))
            async with httpx.AsyncClient(
                transport=transport,
                base_url="http://test",
                headers={"authorization": "Bearer " + TOKEN},
            ) as client:
                payload = {"request_id": REQUEST_ID, "prompt": "Synthetic"}
                pending = asyncio.create_task(client.post("/v1/chat", json=payload))
                try:
                    await asyncio.wait_for(started.wait(), timeout=5)
                    duplicate = await client.post("/v1/chat", json=payload)
                    self.assertEqual(duplicate.status_code, 409)
                    result = await client.post(f"/v1/chat/{REQUEST_ID}/cancel")
                    self.assertEqual(result.status_code, 200)
                    response = await asyncio.wait_for(pending, timeout=5)
                    events = [json.loads(line) for line in response.text.splitlines()]
                    self.assertEqual([event["type"] for event in events], ["delta", "cancelled"])
                    self.assertEqual(
                        (await client.post(f"/v1/chat/{REQUEST_ID}/cancel")).status_code, 404
                    )
                finally:
                    pending.cancel()

    async def test_service_boundary_and_no_egress(self):
        transport = httpx.ASGITransport(app=create_app(TOKEN))
        with patch("socket.socket.connect", side_effect=AssertionError("Unexpected egress")):
            async with httpx.AsyncClient(transport=transport, base_url="http://test") as client:
                self.assertEqual((await client.get("/v1/health")).status_code, 401)
                client.headers["authorization"] = "Bearer " + TOKEN
                self.assertEqual(
                    (
                        await client.get(
                            "/v1/health", headers={"origin": "https://untrusted.invalid"}
                        )
                    ).status_code,
                    403,
                )
                health = await client.get("/v1/health")
                self.assertEqual(health.json()["execution"], [])
                payload = {"request_id": REQUEST_ID, "prompt": "Synthetic question"}
                result = await client.post("/v1/chat", json=payload)
                self.assertEqual(result.status_code, 200)
                events = [json.loads(line) for line in result.text.splitlines()]
                self.assertEqual(events[-1]["type"], "completed")
                self.assertTrue(all(event["provider"] == "demo" for event in events))
                invalid = await client.post("/v1/chat", json={**payload, "provider": "cloud"})
                self.assertEqual(invalid.status_code, 422)
                self.assertNotIn("Synthetic question", invalid.text)
                huge = await client.post("/v1/chat", content=b"x" * 16385)
                self.assertEqual(huge.status_code, 413)
                missing = await client.post(f"/v1/chat/{REQUEST_ID}/cancel")
                self.assertEqual(missing.status_code, 404)
                self.assertEqual((await client.post("/v1/actions", json={})).status_code, 404)


if __name__ == "__main__":
    unittest.main()
