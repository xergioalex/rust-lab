import { defineConfig } from '@playwright/test';

const port = 4461;

/** BROWSERS=chromium,firefox,webkit runs the same tests in the three families. */
const browsers = (process.env.BROWSERS ?? 'chromium').split(',') as (
  | 'chromium'
  | 'firefox'
  | 'webkit'
)[];

export default defineConfig({
  testDir: './tests/e2e',
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  workers: process.env.CI ? 2 : '60%',
  reporter: [['list']],
  use: { baseURL: `http://localhost:${port}`, screenshot: 'only-on-failure' },
  projects: browsers.map((name) => ({
    name,
    // Without a window, Firefox has no WebGL 2. In a machine without a screen, use xvfb-run.
    use: { browserName: name, headless: name !== 'firefox' },
  })),
  webServer: {
    // `--ignore-lock` keeps the server in the foreground, also when an agent runs the tests.
    command: `pnpm exec astro preview --port ${port} --ignore-lock`,
    port,
    // SERVED=1: somebody else, outside the container of the browsers, serves the site.
    reuseExistingServer: Boolean(process.env.SERVED),
  },
});
