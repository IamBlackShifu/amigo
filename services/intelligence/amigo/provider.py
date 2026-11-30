import asyncio
from collections.abc import AsyncIterator
from typing import Protocol

from .contracts import ChatRequest, StreamEvent

DEMO_TEXT = "Demo response. No model or external service was contacted."


class ModelProvider(Protocol):
    def stream(self, request: ChatRequest, cancel: asyncio.Event) -> AsyncIterator[StreamEvent]: ...


class DemoProvider:
    async def stream(
        self, request: ChatRequest, cancel: asyncio.Event
    ) -> AsyncIterator[StreamEvent]:
        for word in DEMO_TEXT.split(" "):
            await asyncio.sleep(0)
            if cancel.is_set():
                yield StreamEvent(request_id=request.request_id, type="cancelled")
                return
            yield StreamEvent(request_id=request.request_id, type="delta", text=word + " ")
        yield StreamEvent(
            request_id=request.request_id,
            type="cancelled" if cancel.is_set() else "completed",
        )
