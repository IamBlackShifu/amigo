"""Synthetic Demo worker that waits for the runtime to drop it."""

import json
import sys
import time

request = json.loads(sys.stdin.readline())
print(
    json.dumps(
        {
            "request_id": request["request_id"],
            "provider": "demo",
            "type": "delta",
            "text": "Synthetic",
        }
    ),
    flush=True,
)
time.sleep(30)
