import { test, expect } from "@playwright/test";

test("navigation, demo streaming, cancellation and local-only requests", async ({ page }) => {
  const outbound: string[] = [];
  await page.route("**/*", async route => {
    const url = new URL(route.request().url());
    if (url.hostname !== "127.0.0.1") { outbound.push(url.href); await route.abort(); }
    else await route.continue();
  });
  await page.goto("/");
  await expect(page.getByRole("heading", { name: /Intelligence with/ })).toBeVisible();
  await page.screenshot({ path: test.info().outputPath("home.png"), fullPage: true });
  await page.getByRole("button", { name: "Enter the constellation" }).click();
  await page.getByLabel("Your message").fill("Synthetic test");
  await page.getByRole("button", { name: "Send demo message" }).click();
  await expect(page.getByRole("status")).toHaveText("Response completed.");
  await expect(page.getByLabel("Demo response")).toContainText("No model or external service was contacted.");
  await page.getByRole("button", { name: "Send demo message" }).click();
  await page.getByRole("button", { name: "Cancel response" }).click();
  await expect(page.getByRole("status")).toHaveText("Response cancelled.");
  for (const name of ["Memory", "Files", "Tasks", "Sentinel", "Settings"]) {
    await page.getByRole("navigation").getByRole("button", { name: new RegExp(name) }).click();
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  }
  expect(outbound).toEqual([]);
});

test("keyboard navigation and minimum desktop layout", async ({ page }) => {
  await page.setViewportSize({ width: 1024, height: 640 });
  await page.goto("/");
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Skip to content" })).toBeFocused();
  const chat = page.getByRole("navigation").getByRole("button", { name: /Chat/ });
  await chat.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByLabel("Your message")).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});
