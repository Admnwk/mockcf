import { defineConfig, devices } from "@playwright/test";

// Os testes de tela: cada um sobe o próprio servidor, com um banco novo, e usa a tela como uma pessoa usaria.
export default defineConfig({
  testDir: "testes/telas",
  testMatch: "*.tela.ts",
  outputDir: "../target/telas",
  fullyParallel: true,
  workers: 2,
  forbidOnly: !!process.env.CI,
  timeout: 30_000,
  expect: { timeout: 6_000 },
  reporter: process.env.CI ? [["list"], ["github"]] : "list",
  use: {
    ...devices["Desktop Chrome"],
    viewport: { width: 1366, height: 860 },
    locale: "pt-BR",
    actionTimeout: 6_000,
    screenshot: "only-on-failure",
  },
});
