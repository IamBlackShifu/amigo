import assert from "node:assert/strict";
import test from "node:test";
import { selectHistory, type HistoryEntry } from "../apps/desktop/src/historyContext.ts";

const entry: HistoryEntry = { provider: "ollama", model: "synthetic", prompt: "First", answer: "Reply", status: "completed", memoryEnriched: false };
const current = { provider: "ollama" as const, model: "synthetic", prompt: "Follow-up" };
const final = [{ role: "user", content: current.prompt }];

test("explicit local history preserves ordered complete pairs without mutating inputs", () => {
  const entries = Object.freeze([Object.freeze(entry)]);
  assert.deepEqual(selectHistory(entries, current, true), [
    { role: "user", content: "First" }, { role: "assistant", content: "Reply" }, ...final,
  ]);
  assert.deepEqual(selectHistory(entries, current, false), final);
});

test("cloud and demo never include history", () => {
  for (const provider of ["openai", "demo"] as const)
    assert.deepEqual(selectHistory([entry], { ...current, provider }, true), final);
});

test("provider/model changes, nonterminal or memory-enriched turns break continuity", () => {
  const variants: Partial<HistoryEntry>[] = [
    { provider: "openai" }, { model: "other" }, { status: "cancelled" },
    { status: "failed" }, { status: "denied" }, { status: "streaming" },
    { memoryEnriched: true }, { answer: "" },
  ];
  for (const variant of variants)
    assert.deepEqual(selectHistory([entry, { ...entry, ...variant }], current, true), final);
});

test("retains at most five recent complete pairs", () => {
  const entries = Array.from({ length: 8 }, (_, i) => ({ ...entry, prompt: String(i) }));
  const result = selectHistory(entries, current, true);
  assert.equal(result.length, 11);
  assert.equal(result[0].content, "3");
  assert.deepEqual(result.at(-1), final[0]);
});

test("UTF-8 bounds retain whole pairs and never truncate the current prompt", () => {
  const exact = { ...current, prompt: "é".repeat(2048) };
  assert.deepEqual(selectHistory([entry], exact, true), [{ role: "user", content: exact.prompt }]);
  assert.throws(() => selectHistory([], { ...exact, prompt: exact.prompt + "a" }, true), /invalid_prompt/);
  assert.throws(() => selectHistory([], { ...current, prompt: " " }, true), /invalid_prompt/);
  assert.deepEqual(selectHistory([{ ...entry, answer: "é".repeat(2048) }], current, true), final);
});
