"""One-request, desktop-owned stdio worker. No listener, paths or tools in input."""

import asyncio
import sys
from pathlib import Path

# -I ignores PYTHONPATH and user site packages. Only this fixed application directory is added.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from amigo.contracts import ChatRequest  # noqa: E402
from amigo.provider import DemoProvider  # noqa: E402


async def main() -> int:
    raw = sys.stdin.buffer.readline(16_385)
    if len(raw) > 16_384 or not raw.endswith(b"\n"):
        return 2
    try:
        request = ChatRequest.model_validate_json(raw)
    except ValueError:
        return 2
    async for event in DemoProvider().stream(request, asyncio.Event()):
        print(event.model_dump_json(), flush=True)
        await asyncio.sleep(0.035)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(asyncio.run(main()))
    except (BrokenPipeError, OSError):
        raise SystemExit(2) from None
