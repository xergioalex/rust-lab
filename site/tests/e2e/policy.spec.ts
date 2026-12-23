import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';

/** `astro preview` does not read `_headers`, so the test puts the policy on each page. */
const policy = readFileSync('dist/_headers', 'utf8').match(/Content-Security-Policy: (.+)/)?.[1];
const paths = [...readFileSync('dist/sitemap-0.xml', 'utf8').matchAll(/<loc>([^<]+)<\/loc>/g)].map(
  ([, url]) => new URL(url as string).pathname,
);

for (let part = 0; part < 6; part += 1) {
  test(`every page works with the real security policy, part ${part + 1}`, async ({ page }) => {
    if (!policy) throw new Error('There is no policy');
    const refused: string[] = [];
    page.on('console', (message) => {
      if (message.type() === 'error') refused.push(`${page.url()}: ${message.text()}`);
    });
    await page.route('**/*', async (route) => {
      if (!/document|script/.test(route.request().resourceType())) return route.fallback();
      const response = await route.fetch();
      const headers = { ...response.headers(), 'content-security-policy': policy };
      return route.fulfill({ response, headers });
    });
    for (const path of paths.filter((_, index) => index % 6 === part)) {
      await page.goto(path);
      const demo = page.locator('section[aria-label^="Demo:"]').first();
      if ((await demo.count()) === 0) continue;
      await demo.scrollIntoViewIfNeeded();
      await expect(demo.locator('[data-state="done"]').first(), path).toBeVisible();
    }
    expect(refused).toEqual([]);
  });
}
