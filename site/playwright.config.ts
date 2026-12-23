import { defineConfig } from '@playwright/test';

const port = 4461;

export default defineConfig({
  testDir: './tests/e2e',
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  workers: process.env.CI ? 2 : '60%',
  reporter: [['list']],
  use: { baseURL: `http://localhost:${port}`, screenshot: 'only-on-failure' },
  projects: [{ name: 'chromium', use: { browserName: 'chromium' } }],
  webServer: {
    // `--ignore-lock` keeps the server in the foreground, also when an agent runs the tests.
    command: `pnpm exec astro preview --port ${port} --ignore-lock`,
    port,
    reuseExistingServer: false,
  },
});
