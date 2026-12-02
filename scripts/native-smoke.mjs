import { chromium, expect } from "@playwright/test";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { execFile } from "node:child_process";
import { promisify } from "node:util";

let browser;
for (let attempt = 0; attempt < 40; attempt++) {
  try { browser = await chromium.connectOverCDP("http://127.0.0.1:12982"); break; }
  catch { await new Promise(resolve => setTimeout(resolve, 500)); }
}
if (!browser) throw new Error("Native WebView2 debug endpoint unavailable");
try {
  const context = browser.contexts()[0];
  let page;
  for (let attempt = 0; attempt < 40; attempt++) {
    page = context.pages().find(page => /tauri/.test(page.url()));
    if (page) break;
    await new Promise(resolve => setTimeout(resolve, 500));
  }
  if (!page) throw new Error("Native app page unavailable");
  await expect(page.getByRole("heading", { name: /Intelligence with/ })).toBeVisible();
  const offline = await page.evaluate(async () => {
    try {
      await window.__TAURI_INTERNALS__.invoke("prepare_chat", {
        request: { provider: "openai", model: "synthetic-model", prompt: "Synthetic test" },
      });
      return false;
    } catch (error) { return String(error) === "offline"; }
  });
  if (!offline) throw new Error("Native offline policy failed");
  await page.getByRole("button", { name: "Enter the constellation" }).click();
  await page.getByLabel("Your message").fill("Synthetic native smoke test");
  await page.getByRole("button", { name: "Send demo message" }).click();
  await expect(page.getByRole("status")).toHaveText("Response completed.", { timeout: 30000 });
  await expect(page.getByLabel("Demo response").last()).toContainText("No model or external service was contacted.");
  await page.getByRole("combobox", { name: "Provider", exact: true }).selectOption("openai");
  await page.getByLabel("Model name").fill("synthetic-model");
  await page.getByLabel("Your message").fill("Synthetic native confirmation\nline two");
  await page.getByLabel("Block direct cloud requests").click();
  await expect(page.getByLabel("Block direct cloud requests")).not.toBeChecked();
  for (const action of ["Deny", "Cancel"]) {
    const helper = promisify(execFile)("powershell", [
      "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
      resolve("scripts/cancel-native-confirmation.ps1"), "-AppProcessId", process.env.AMIGO_SMOKE_PID,
      "-Action", action,
    ], { windowsHide: true, timeout: 25000 });
    const dialogResult = helper.then(result => ({ result }), error => ({ error }));
    await page.getByRole("button", { name: "Review in system dialog" }).click();
    const result = await dialogResult;
    if (result.error) throw result.error;
    await expect(page.getByRole("status")).toHaveText("Cloud request denied. Nothing was sent.", { timeout: 10000 });
    await expect(page.getByLabel("Model response").last()).toContainText("Request denied. Nothing was sent.");
    console.log(result.result.stdout.trim());
  }
  await page.getByLabel("Block direct cloud requests").click();
  await expect(page.getByLabel("Block direct cloud requests")).toBeChecked();
  await mkdir(".local", { recursive: true });
  await page.screenshot({ path: resolve(".local/g1-native.png"), fullPage: true });
  console.log("PASS: native WebView2, typed IPC, Python worker stream and offline cloud denial.");
} finally { await browser.close(); }
