export const DEMO_TEXT = "Demo response. No model or external service was contacted.";

export async function* demoStream(signal: AbortSignal, delay = 35): AsyncGenerator<string> {
  for (const word of DEMO_TEXT.split(" ")) {
    if (signal.aborted) return;
    await new Promise<void>((resolve) => {
      const finish = () => {
        clearTimeout(timer);
        signal.removeEventListener("abort", finish);
        resolve();
      };
      const timer = setTimeout(finish, delay);
      signal.addEventListener("abort", finish, { once: true });
    });
    if (signal.aborted) return;
    yield word + " ";
  }
}
