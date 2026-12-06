// Pure, local-only history selection. Not an authorization or transport boundary.
export type HistoryEntry = {
  provider: "demo" | "ollama" | "openai";
  model: string;
  prompt: string;
  answer: string;
  status: string;
  memoryEnriched: boolean;
};
export type ContextMessage = { role: "user" | "assistant"; content: string };
const MAX_BYTES = 4096;
const MAX_PAIRS = 5;
const bytes = (value: string) => new TextEncoder().encode(value).length;

export function selectHistory(
  entries: readonly HistoryEntry[],
  current: { provider: HistoryEntry["provider"]; model: string; prompt: string },
  includeHistory: boolean,
): ContextMessage[] {
  const currentBytes = bytes(current.prompt);
  if (!current.prompt.trim() || currentBytes > MAX_BYTES) throw new Error("invalid_prompt");
  const result: ContextMessage[] = [{ role: "user", content: current.prompt }];
  // Never automatically transmit history to the cloud.
  if (!includeHistory || current.provider !== "ollama") return result;
  let remaining = MAX_BYTES - currentBytes;
  let pairs = 0;
  for (let i = entries.length - 1; i >= 0 && pairs < MAX_PAIRS; i--) {
    const entry = entries[i];
    // Stop at a discontinuity rather than silently stitching unrelated turns.
    if (entry.provider !== current.provider || entry.model !== current.model ||
        entry.status !== "completed" || entry.memoryEnriched ||
        !entry.prompt.trim() || !entry.answer.trim()) break;
    const cost = bytes(entry.prompt) + bytes(entry.answer);
    if (cost > remaining) break;
    result.unshift({ role: "user", content: entry.prompt },
      { role: "assistant", content: entry.answer });
    remaining -= cost;
    pairs++;
  }
  return result;
}
