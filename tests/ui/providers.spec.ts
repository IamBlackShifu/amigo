import { test, expect } from "@playwright/test";

test("browser preview cannot select real providers and keeps session history", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Enter the constellation" }).click();
  await expect(page.getByRole("option", { name: "Ollama · this device" })).toBeDisabled();
  await expect(page.getByRole("option", { name: "OpenAI · cloud" })).toBeDisabled();
  await page.getByLabel("Your message").fill("Synthetic history entry");
  await page.getByRole("button", { name: "Send demo message" }).click();
  await expect(page.getByRole("status")).toHaveText("Response completed.");
  await page.getByRole("navigation").getByRole("button", { name: /Settings/ }).click();
  await page.getByRole("navigation").getByRole("button", { name: /Chat/ }).click();
  await expect(page.getByLabel("Session history")).toContainText("Synthetic history entry");
  await page.getByRole("button", { name: "Clear session history" }).click();
  await expect(page.getByLabel("Session history")).toBeEmpty();
});

test("cloud requests route through the native runtime, not a web-only approval", async ({ page }) => {
  await page.addInitScript(() => {
    const calls: { command: string; args: any }[] = [];
    (window as any).__testCalls = calls;
    (window as any).isTauri = true;
    (window as any).__TAURI_INTERNALS__ = {
      transformCallback: () => 1,
      unregisterCallback: () => {},
      invoke: async (command: string, args: any) => {
        calls.push({ command, args });
        if (command === "prepare_chat") return {
          id: "synthetic-ticket", request: args.request,
          destination: "https://api.openai.com/v1/chat/completions",
          expires_in_seconds: 60, output_token_limit: 512,
        };
        if (command === "run_chat") throw "provider_unreachable";
      },
    };
  });
  await page.goto("/");
  await page.getByRole("button", { name: "Enter the constellation" }).click();
  await page.getByRole("combobox", { name: "Provider", exact: true }).selectOption("openai");
  await page.getByLabel("Model name").fill("synthetic-model");
  await page.getByLabel("Your message").fill("Synthetic exact message");
  await expect(page.getByRole("button", { name: "Review in system dialog" })).toBeDisabled();
  await page.getByLabel("Block direct cloud requests").uncheck();
  await expect(page.getByText(/Destination: api.openai.com/)).toBeVisible();
  await page.getByRole("button", { name: "Review in system dialog" }).click();
  await expect(page.getByRole("status")).toContainText("provider_unreachable");
  const calls = await page.evaluate(() => (window as any).__testCalls);
  expect(calls.find((c: any) => c.command === "prepare_chat").args.request.prompt).toBe("Synthetic exact message");
  expect(calls.filter((c: any) => c.command === "run_chat").length).toBe(1);
  await expect(page.getByRole("combobox", { name: "Provider", exact: true })).toHaveValue("openai");
});

test("typography uses the chosen local families", async ({ page }) => {
  await page.goto("/");
  expect(await page.locator("body").evaluate(el => getComputedStyle(el).fontFamily)).toContain("Bahnschrift");
  expect(await page.getByRole("heading", { level: 1 }).evaluate(el => getComputedStyle(el).fontFamily)).toContain("Agency FB");
  await page.emulateMedia({ colorScheme: "dark" });
  await page.screenshot({ path: test.info().outputPath("g1-dark.png"), fullPage: true });
});
