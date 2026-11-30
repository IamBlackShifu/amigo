from typing import Literal

from pydantic import BaseModel, ConfigDict, Field, field_validator


class StrictModel(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)


class EmptyArgs(StrictModel):
    pass


class ActionRequest(StrictModel):
    request_id: str = Field(
        min_length=36,
        max_length=36,
        pattern=r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
    )
    capability: str = Field(min_length=1, max_length=64)
    args: EmptyArgs
    purpose: str = Field(min_length=1, max_length=256)
    schema_version: Literal[1]

    @field_validator("schema_version", mode="before")
    @classmethod
    def reject_bool_version(cls, value: object) -> object:
        if isinstance(value, bool):
            raise ValueError("Boolean is not a schema version")
        return value


class ChatRequest(StrictModel):
    request_id: str = Field(
        min_length=36,
        max_length=36,
        pattern=r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
    )
    prompt: str = Field(min_length=1, max_length=4096)
    provider: Literal["demo"] = "demo"


class StreamEvent(StrictModel):
    request_id: str
    type: Literal["delta", "completed", "cancelled"]
    text: str = ""
    provider: Literal["demo"] = "demo"
