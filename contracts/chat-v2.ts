import Ajv from "ajv";
import schema from "./chat-v2.schema.json" with { type: "json" };

export type LocalChatRequestV2 = {
  schema_version: 2;
  provider: "ollama";
  model: string;
  messages: { role: "user" | "assistant"; content: string }[];
};
const structural = new Ajv({ allErrors: false }).compile<LocalChatRequestV2>(schema);

// Draft-07 cannot express aggregate UTF-8 byte limits or alternating roles.
// This is a frontend contract check, not the authoritative native boundary.
export function validateLocalChatV2(input: unknown): input is LocalChatRequestV2 {
  if (!structural(input) || input.model.toLowerCase().includes("cloud")) return false;
  if (input.messages.length % 2 !== 1) return false;
  const encoder = new TextEncoder();
  let bytes = 0;
  for (const [index, message] of input.messages.entries()) {
    if (message.role !== (index % 2 === 0 ? "user" : "assistant") || !message.content.trim()) return false;
    bytes += encoder.encode(message.content).length;
    if (bytes > 4096) return false;
  }
  return true;
}
