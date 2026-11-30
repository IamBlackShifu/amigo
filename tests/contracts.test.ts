import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { validateAction } from "../contracts/action.ts";
import { demoStream, DEMO_TEXT } from "../apps/desktop/src/demo.ts";

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
test("shared action cases obey the JSON schema", () => {
  const validate = validateAction;
  for (const item of read("../fixtures/action-cases.json")) {
    assert.equal(validate(item.request), item.valid, item.name);
  }
});
test("demo is deterministic and cancellation keeps the prefix", async () => {
  let text = "";
  for await (const delta of demoStream(new AbortController().signal, 0)) text += delta;
  assert.equal(text.trim(), DEMO_TEXT);
  const controller = new AbortController();
  const stream = demoStream(controller.signal, 0);
  assert.equal((await stream.next()).value, "Demo ");
  controller.abort();
  assert.equal((await stream.next()).done, true);
});
