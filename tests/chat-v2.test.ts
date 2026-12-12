import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import test from "node:test";
import { validateLocalChatV2 } from "../contracts/chat-v2.ts";
import { selectHistory } from "../apps/desktop/src/historyContext.ts";
const user = (content: string) => ({ role: "user", content });
const assistant = (content: string) => ({ role: "assistant", content });
const request = (messages: unknown[]) => ({ schema_version: 2, provider: "ollama", model: "synthetic", messages });

test("accepts isolated local history selection and one user message", () => {
  const current = { provider: "ollama" as const, model: "synthetic", prompt: "Follow-up" };
  const messages = selectHistory([{ ...current, answer: "Reply", status: "completed", memoryEnriched: false }], current, true);
  assert.equal(validateLocalChatV2(request(messages)), true);
  assert.equal(validateLocalChatV2(request([user("Hello")])), true);
});

test("rejects cloud, demo, remote model names, unknown versions and authority fields", () => {
  const valid = request([user("Hello")]);
  for (const invalid of [
    { ...valid, provider: "openai" }, { ...valid, provider: "demo" },
    { ...valid, model: "model:cloud" }, { ...valid, model: "bad model" },
    { ...valid, schema_version: 1 }, { ...valid, approved: true },
    request([{ ...user("Hello"), authority: true }]), null, {},
  ]) assert.equal(validateLocalChatV2(invalid), false);
});

test("rejects malformed order, unsupported roles, blank messages and too many turns", () => {
  for (const messages of [
    [], [assistant("Hello")], [user("a"), assistant("b")],
    [user("a"), user("b"), user("c")], [user(" ")],
    [user("a"), { role: "system", content: "b" }, user("c")],
    Array.from({ length: 13 }, (_, i) => i % 2 ? assistant("a") : user("a")),
  ]) assert.equal(validateLocalChatV2(request(messages)), false);
});

test("checks aggregate UTF-8 bytes, not merely character count", () => {
  assert.equal(validateLocalChatV2(request([user("é".repeat(2048))])), true);
  assert.equal(validateLocalChatV2(request([user("é".repeat(2048) + "a")])), false);
  assert.equal(validateLocalChatV2(request([user("a"), assistant("é".repeat(2047)), user("b")])), true);
  assert.equal(validateLocalChatV2(request([user("a"), assistant("é".repeat(2047)), user("bc")])), false);
});

test("shared native contract fixtures", () => {
  const cases = JSON.parse(readFileSync(new URL("../fixtures/chat-v2-cases.json", import.meta.url), "utf8"));
  for (const item of cases) assert.equal(validateLocalChatV2(item.request), item.valid, item.name);
});
