import json
import subprocess
import sys
import unittest
from pathlib import Path

WORKER = Path(__file__).resolve().parents[1] / "worker.py"
PAYLOAD = {
    "request_id": "00000000-0000-0000-0000-000000000001",
    "provider": "demo",
    "prompt": "Synthetic example",
}


class WorkerTests(unittest.TestCase):
    def run_worker(self, payload):
        return subprocess.run(
            [sys.executable, "-I", "-u", str(WORKER)],
            input=json.dumps(payload) + "\n",
            text=True,
            capture_output=True,
            timeout=30,
            check=False,
        )

    def test_private_pipe_protocol(self):
        result = self.run_worker(PAYLOAD)
        self.assertEqual(result.returncode, 0, result.stderr)
        events = [json.loads(line) for line in result.stdout.splitlines()]
        self.assertEqual(events[-1]["type"], "completed")
        self.assertTrue(all(event["request_id"] == PAYLOAD["request_id"] for event in events))
        self.assertTrue(all(event["provider"] == "demo" for event in events))
        self.assertNotIn(PAYLOAD["prompt"], result.stdout)
        self.assertEqual(result.stderr, "")

    def test_unknown_provider_and_oversized_input_fail_without_echo(self):
        for payload in [
            {**PAYLOAD, "provider": "cloud"},
            {**PAYLOAD, "prompt": "x" * 20_000},
            {**PAYLOAD, "approved": True},
        ]:
            result = self.run_worker(payload)
            self.assertEqual(result.returncode, 2)
            self.assertEqual(result.stdout, "")
            self.assertEqual(result.stderr, "")
