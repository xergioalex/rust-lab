import { globSync, readFileSync } from 'node:fs';
import { expect, type Page, test } from '@playwright/test';

/** `astro preview` does not read `_headers`, so the test puts the policy on each page. */
const policy = readFileSync('dist/_headers', 'utf8').match(/Content-Security-Policy: (.+)/)?.[1];
const paths = [...readFileSync('dist/sitemap-0.xml', 'utf8').matchAll(/<loc>([^<]+)<\/loc>/g)].map(
  ([, url]) => new URL(url as string).pathname,
);

/** Which files give a style to each class, in the whole site. */
const styled = new Map<string, string[]>();
for (const file of globSync('dist/_astro/*.css')) {
  for (const [, name = ''] of readFileSync(file, 'utf8').matchAll(/\.((?:svelte|tx)-[\w-]+)/g)) {
    styled.set(name, [...(styled.get(name) ?? []), file.replace('dist', '')]);
  }
}

/** Classes on the page whose styles did not arrive. */
async function naked(page: Page): Promise<string[]> {
  const { classes, sheets } = await page.evaluate(() => ({
    classes: [
      ...new Set([...document.querySelectorAll('[class]')].flatMap((e) => [...e.classList])),
    ],
    sheets: [...document.styleSheets].map((sheet) => sheet.href && new URL(sheet.href).pathname),
  }));
  return classes.filter((name) => {
    const files = styled.get(name);
    return files && !files.some((file) => sheets.includes(file));
  });
}

for (let part = 0; part < 6; part += 1) {
  test(`every page works with the real security policy, part ${part + 1}`, async ({ page }) => {
    // It looks at the policy and not at the speed: a browser that paints without a card is slow.
    test.setTimeout(60_000);
    if (!policy) throw new Error('There is no policy');
    const refused: string[] = [];
    page.on('console', (message) => {
      if (message.type() === 'error') refused.push(`${page.url()}: ${message.text()}`);
    });
    await page.route('**/*', async (route) => {
      if (!/document|script/.test(route.request().resourceType())) return route.fallback();
      try {
        const response = await route.fetch();
        const headers = { ...response.headers(), 'content-security-policy': policy };
        await route.fulfill({ response, headers });
      } catch {
        // The visitor left before this file arrived. If a page needed it, its demo would not finish.
      }
    });
    for (const path of paths.filter((_, index) => index % 6 === part)) {
      await page.goto(path);
      const demo = page.locator('section[aria-label^="Demo:"]').first();
      if ((await demo.count()) > 0) {
        await demo.scrollIntoViewIfNeeded();
        await expect(demo.locator('[data-state="done"]').first(), path).toBeVisible({
          timeout: 15_000,
        });
      }
      expect(await naked(page), path).toEqual([]);
    }
    expect(refused).toEqual([]);
  });
}
