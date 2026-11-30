"""In-process development ASGI service. No network server entry point."""

import asyncio
import secrets

from fastapi import FastAPI, Request
from fastapi.exceptions import RequestValidationError
from fastapi.responses import JSONResponse, StreamingResponse

from .contracts import ChatRequest
from .provider import DemoProvider

MAX_BODY_BYTES = 16_384
MAX_STREAMS = 4


def create_app(token: str) -> FastAPI:
    if len(token) < 32:
        raise ValueError("Use a fresh per-instance secret of at least 32 characters")
    app = FastAPI(docs_url=None, redoc_url=None, openapi_url=None)
    active: dict[str, asyncio.Event] = {}
    provider = DemoProvider()

    @app.middleware("http")
    async def boundary(request: Request, call_next):
        # G0 has no approved browser origins. No CORS middleware is installed.
        if request.headers.get("origin") is not None:
            return JSONResponse({"code": "origin_denied"}, status_code=403)
        if not secrets.compare_digest(
            request.headers.get("authorization", "").encode(),
            ("Bearer " + token).encode(),
        ):
            return JSONResponse({"code": "unauthorized"}, status_code=401)
        body = bytearray()
        async for chunk in request.stream():
            body.extend(chunk)
            if len(body) > MAX_BODY_BYTES:
                return JSONResponse({"code": "request_too_large"}, status_code=413)
        # Starlette's cached request body is replayed to downstream validation.
        request._body = bytes(body)
        return await call_next(request)

    @app.exception_handler(RequestValidationError)
    async def invalid_request(_request, _error):
        # Framework defaults can echo sensitive input; return only a stable code.
        return JSONResponse({"code": "invalid_request"}, status_code=422)

    @app.get("/v1/health")
    async def health():
        return {
            "schema_version": 1,
            "mode": "development-demo",
            "execution": [],
            "provider": "demo",
            "isolated": False,
        }

    @app.post("/v1/chat")
    async def chat(payload: ChatRequest):
        if payload.request_id in active:
            return JSONResponse({"code": "duplicate_request"}, status_code=409)
        if len(active) >= MAX_STREAMS:
            return JSONResponse({"code": "busy"}, status_code=429)
        cancel = asyncio.Event()
        active[payload.request_id] = cancel

        async def events():
            try:
                async for event in provider.stream(payload, cancel):
                    yield event.model_dump_json() + "\n"
            finally:
                cancel.set()
                active.pop(payload.request_id, None)

        return StreamingResponse(events(), media_type="application/x-ndjson")

    @app.post("/v1/chat/{request_id}/cancel")
    async def cancel_chat(request_id: str):
        cancel = active.get(request_id)
        if cancel is None:
            return JSONResponse({"code": "not_found"}, status_code=404)
        cancel.set()
        return {"status": "cancellation_requested"}

    return app
