import { chromium, expect } from "@playwright/test";
import { mkdir } from "node:fs/promises";
import { basename, resolve } from "node:path";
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
  const fact = process.env.AMIGO_SMOKE_FACT;
  if (!fact) throw new Error("Run native smoke through native-smoke.ps1");
  const fixture = process.env.AMIGO_SMOKE_PDF;
  if (fixture) {
    await page.getByRole("navigation").getByRole("button", { name: "Files" }).click();
    if (!process.argv.includes("--recall")) {
      await page.getByRole("button", { name: "Import file" }).click();
      await promisify(execFile)("powershell", [
        "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
        resolve("scripts/select-smoke-pdf.ps1"), "-AppProcessId", process.env.AMIGO_SMOKE_PID,
        "-Fixture", fixture,
      ], { windowsHide: true, timeout: 20000 }).catch(async error => {
        throw new Error(`PDF picker failed. Files status: ${await page.getByRole("status").textContent()}`, { cause: error });
      });
      await expect(page.getByRole("status")).toHaveText("File imported.", { timeout: 15000 });
    }
    await page.getByRole("button", { name: basename(fixture), exact: true }).click();
    await expect(page.getByRole("status")).toHaveText("Preview ready.", { timeout: 15000 });
    await expect(page.locator("pre")).toContainText("Page 2\nSynthetic orbit");
    await page.getByLabel("Find a phrase in this file").fill("synthetic orbit");
    await page.getByRole("button", { name: "Find evidence" }).click();
    const evidence = page.getByRole("list", { name: "Document evidence" });
    await expect(evidence).toContainText("Synthetic orbit", { timeout: 15000 });
    await expect(evidence).toContainText(`${basename(fixture)} · Page 2`);
    await page.getByLabel("Find a phrase in this file").fill("unrelated synthetic phrase");
    await page.getByRole("button", { name: "Find evidence" }).click();
    await expect(page.getByRole("status")).toHaveText("No matching evidence in this file.", { timeout: 15000 });
    await expect(evidence).toHaveCount(0);
    await page.getByLabel("Search mode").selectOption("question");
    await page.getByLabel("Question about this file").fill("What is the synthetic orbit?");
    await page.getByRole("button", { name: "Find answer excerpts" }).click();
    await expect(evidence).toContainText(`${basename(fixture)} · Page 2`, { timeout: 15000 });
    await page.getByLabel("Question about this file").fill("What is the fictional password?");
    await page.getByRole("button", { name: "Find answer excerpts" }).click();
    await expect(page.getByRole("status")).toHaveText("No matching evidence in this file.", { timeout: 15000 });
    await expect(evidence).toHaveCount(0);
    console.log(process.argv.includes("--recall")
      ? "PASS: managed PDF reopen after desktop restart."
      : "PASS: native PDF picker, import and page-numbered preview.");
    if (process.argv.includes("--recall")) {
      const fileName = basename(fixture);
      const id = await page.evaluate(async name => {
        const files = await window.__TAURI_INTERNALS__.invoke("list_files");
        return files.find(([, filename]) => filename === name)?.[0];
      }, fileName);
      if (!id) throw new Error("Managed PDF ID missing");
      await page.getByRole("button", { name: `Remove copy of ${fileName}`, exact: true }).click();
      await page.getByRole("button", { name: "Cancel removal" }).click();
      await expect(page.getByRole("button", { name: fileName, exact: true })).toBeVisible();
      await page.getByRole("button", { name: `Remove copy of ${fileName}`, exact: true }).click();
      await page.getByRole("button", { name: "Delete managed copy", exact: true }).click();
      await expect(page.getByRole("status")).toHaveText("Managed copy deleted.");
      await expect(page.getByRole("button", { name: fileName, exact: true })).toHaveCount(0);
      await expect(page.locator("pre")).toHaveCount(0);
      const absent = await page.evaluate(async fileId => {
        try {
          await window.__TAURI_INTERNALS__.invoke("search_file", { id: fileId, query: "Synthetic orbit" });
          return false;
        } catch (error) { return String(error) === "file_unavailable"; }
      }, id);
      if (!absent) throw new Error("Deleted PDF could still be searched");
      console.log("PASS: managed PDF deletion clears preview and prevents further retrieval.");
    }
    await page.getByRole("navigation").getByRole("button", { name: "Home" }).click();
  }
  await page.getByRole("button", { name: "Open Memory" }).click();
  if (process.argv.includes("--recall")) {
    await page.getByLabel("Search saved facts").fill(fact);
    await page.getByRole("button", { name: "Search", exact: true }).click();
    await expect(page.getByText("Source: Revised native fixture")).toBeVisible();
    await page.getByRole("button", { name: "Delete fact" }).click();
    await expect(page.getByRole("status")).toHaveText("Fact deleted.");
    console.log("PASS: native memory recall after desktop restart.");
  } else {
  const editor = page.locator(".memory-panel textarea");
  await editor.fill(fact);
  await page.getByLabel("Source", { exact: true }).fill("Native smoke fixture");
  await page.getByRole("button", { name: "Save fact" }).click();
  await expect(page.getByRole("status")).toHaveText("Fact saved.");
  await page.getByLabel("Search saved facts").fill(fact);
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(page.getByText("Source: Native smoke fixture")).toBeVisible();
  await page.getByRole("button", { name: "Edit fact" }).click();
  await editor.fill(`Updated ${fact}`);
  await page.getByRole("button", { name: "Save changes" }).click();
  await expect(page.getByRole("status")).toHaveText("Fact updated.");
  await page.getByLabel("Search saved facts").fill(`Updated ${fact}`);
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await page.getByRole("button", { name: "Delete fact" }).click();
  await expect(page.getByRole("status")).toHaveText("Fact deleted.");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(page.getByRole("status")).toHaveText("No matching facts.");
  const navigate = name => page.getByRole("navigation").getByRole("button", { name }).click();
  const sendWithMemory = async query => {
    await navigate("Chat");
    await page.getByLabel("Memory search for this message").fill(query);
    await page.getByLabel("Your message").fill("Synthetic context verification");
    await page.getByRole("button", { name: "Send demo message" }).click();
    await expect(page.getByRole("status")).toHaveText("Response completed.");
    await expect(page.getByRole("button", { name: "Send demo message" })).toBeEnabled();
    return page.getByLabel("Session history").getByRole("article").last();
  };
  const afterDelete = await sendWithMemory(fact);
  await expect(afterDelete).not.toContainText("Memory evidence");
  await navigate("Memory");
  await editor.fill(fact);
  await page.getByLabel("Source", { exact: true }).fill("Native smoke fixture");
  await page.getByRole("button", { name: "Save fact" }).click();
  await expect(page.getByRole("status")).toHaveText("Fact saved.");
  const afterSave = await sendWithMemory(fact);
  await expect(afterSave).toContainText(fact);
  await expect(afterSave).toContainText("Native smoke fixture");
  await navigate("Memory");
  await page.getByLabel("Search saved facts").fill(fact);
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await page.getByRole("button", { name: "Edit fact" }).click();
  await editor.fill(`Revised ${fact}`);
  await page.getByLabel("Source", { exact: true }).fill("Revised native fixture");
  await page.getByRole("button", { name: "Save changes" }).click();
  await expect(page.getByRole("status")).toHaveText("Fact updated.");
  const afterEdit = await sendWithMemory(fact);
  await expect(afterEdit).toContainText(`Revised ${fact}`);
  await expect(afterEdit).not.toContainText(JSON.stringify(fact));
  await expect(afterEdit).not.toContainText("Native smoke fixture");
  await page.getByRole("navigation").getByRole("button", { name: "Home" }).click();
  console.log("PASS: native memory save, recall, edit and deletion.");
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
  await expect(page.getByLabel("Memory search for this message")).toHaveCount(0);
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
  }
} finally { await browser.close(); }
