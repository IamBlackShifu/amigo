import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { demoStream } from "./demo";

export type Provider = "demo" | "ollama" | "openai";
export type ChatRequest = { provider: Provider; model: string; prompt: string };
export type Proposal = {
  id: string; request: ChatRequest; destination: string;
  expires_in_seconds: number; output_token_limit: number;
};
export type ChatEvent = {
  request_id: string; kind: "delta" | "completed" | "cancelled" | "failed" | "denied";
  text: string; code: string | null;
};
export const native = isTauri();
let preview: Proposal | null = null;
let previewCancel: AbortController | null = null;

export async function prepare(request: ChatRequest): Promise<Proposal> {
  if (native) return invoke("prepare_chat", { request });
  if (request.provider !== "demo") throw new Error("native_desktop_required");
  if (!request.prompt.trim() || new TextEncoder().encode(request.prompt).length > 4096) throw new Error("invalid_prompt");
  preview = {
    id: crypto.randomUUID(), request: { ...request },
    destination: "Browser demo preview", expires_in_seconds: 60, output_token_limit: 512,
  };
  return preview;
}

export async function run(proposal: Proposal, onEvent: (event: ChatEvent) => void) {
  if (native) {
    const channel = new Channel<ChatEvent>();
    let finish: () => void = () => {};
    const terminal = new Promise<void>(resolve => { finish = resolve; });
    channel.onmessage = event => {
      onEvent(event);
      if (event.kind !== "delta") finish();
    };
    await invoke<void>("run_chat", { id: proposal.id, onEvent: channel });
    // A command result and channel messages can reach the webview independently.
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
      await Promise.race([terminal, new Promise<never>((_, reject) => {
        timer = setTimeout(() => reject(new Error("channel_incomplete")), 5000);
      })]);
    } finally { if (timer) clearTimeout(timer); }
    return;
  }
  if (preview?.id !== proposal.id) throw new Error("approval_missing");
  preview = null;
  const controller = new AbortController();
  previewCancel = controller;
  try {
    for await (const text of demoStream(controller.signal)) {
      onEvent({ request_id: proposal.id, kind: "delta", text, code: null });
    }
    onEvent({ request_id: proposal.id, kind: controller.signal.aborted ? "cancelled" : "completed", text: "", code: null });
  } finally { previewCancel = null; }
}

export async function cancel(id: string) {
  if (native) await invoke("cancel_chat", { id });
  else previewCancel?.abort();
}
export async function setOffline(value: boolean) {
  if (native) await invoke("set_offline", { value });
  else if (!value) throw new Error("native_desktop_required");
}
export async function saveKey(secret: string) {
  if (!native) throw new Error("native_desktop_required");
  await invoke("save_api_key", { secret });
}
export async function deleteKey() {
  if (!native) throw new Error("native_desktop_required");
  await invoke("delete_api_key");
}
export function errorCode(error: unknown): string {
  const value = error instanceof Error ? error.message : String(error);
  // Do not reflect arbitrary provider/network errors or secrets into the UI.
  return /^[a-z_]{1,64}$/.test(value) ? value : "request_failed";
}
