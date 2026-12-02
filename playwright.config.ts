import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "./tests/ui",
  workers: 1,
  use: { baseURL: "http://127.0.0.1:1420", headless: true,
    channel: process.env.CI ? undefined : "msedge" },
  webServer: { command: "npm run dev", url: "http://127.0.0.1:1420", reuseExistingServer: false },
});
