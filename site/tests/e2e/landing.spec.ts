import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

test.beforeEach(({ page }) => {
  page.on('pageerror', (error) => {
    throw error;
  });
});

test('the first page answers, and lets you steal a password', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { level: 1 })).toContainText('Rust');
  const words = (await page.locator('#short-answer').innerText()).split(/\s+/).length;
  expect(words).toBeGreaterThanOrEqual(40);
  expect(words).toBeLessThanOrEqual(60);
  const scene = page.getByRole('region', { name: 'Demo: Crime scene' });
  await scene.scrollIntoViewIfNeeded();
  await scene.getByRole('slider').focus();
  await page.keyboard.press('End');
  await expect(page.locator('.answer')).toContainText('password=');
  await page.getByRole('button', { name: 'Rust', exact: true }).click();
  await expect(page.locator('.answer')).toContainText('Rust stopped the program');
});

test('the visits lead to demos that exist', async ({ page, request }) => {
  await page.goto('/');
  await page.getByRole('link', { name: 'I have five minutes' }).click();
  await expect(page.locator('#five-minutes')).toBeInViewport();
  const inside = await page
    .locator('main a[href^="/"]')
    .evaluateAll((links) => [...new Set(links.map((a) => (a as HTMLAnchorElement).pathname))]);
  expect(inside.length).toBeGreaterThanOrEqual(25);
  for (const path of inside) expect((await request.get(path)).status(), path).toBe(200);
});

test('the visit of five minutes goes from one demo to the next', async ({ page }) => {
  await page.goto('/');
  await page.locator('section[aria-label^="Demo:"]').first().scrollIntoViewIfNeeded();
  // The first demo of the page takes its final height when it wakes up.
  await expect(page.locator('[data-state="done"]').first()).toBeVisible();
  await page.locator('#five-minutes ~ ol a').first().press('Enter');
  const visit = page.getByRole('complementary', { name: 'Your visit' });
  for (let stop = 1; stop < 5; stop += 1) {
    await expect(visit).toContainText(`stop ${stop} of 5`);
    // The demo takes its final height when it wakes up, and moves the button.
    await expect(
      page.locator('section[aria-label^="Demo:"] [data-state="done"]').first(),
    ).toBeVisible();
    await visit.getByRole('link', { name: /^Next/ }).click();
  }
  await expect(visit).toContainText('That was the last one');
  await page.goto('/demos/moves/');
  await expect(
    page.locator('section[aria-label^="Demo:"] [data-state="done"]').first(),
  ).toBeVisible();
  await expect(visit).toHaveCount(0);
});

test('the catalogue filters by theme and by kind', async ({ page }) => {
  await page.goto('/demos/');
  const cards = page.locator('main section li');
  await expect(cards).toHaveCount(60);
  await page.getByRole('button', { name: 'Recorded', exact: true }).click();
  await expect(cards).not.toHaveCount(60);
  const recorded = await cards.count();
  expect(recorded).toBeGreaterThan(0);
  expect(recorded).toBeLessThan(60);
  await page.getByRole('button', { name: 'Worlds', exact: true }).click();
  await page.getByRole('button', { name: 'All', exact: true }).click();
  await expect(cards).toHaveCount(5);
});

test('the course goes from the first lesson to the last project', async ({ page }) => {
  await page.goto('/learn/');
  await page.getByRole('link', { name: 'Hello, and the basics' }).click();
  await page.waitForURL('**/learn/hello-basics/');
  let pages = 1;
  while ((await page.locator('a[rel="next"]').count()) > 0) {
    const next = page.locator('a[rel="next"]');
    const href = (await next.getAttribute('href')) ?? '';
    await next.click();
    await page.waitForURL(`**${href}`);
    pages += 1;
  }
  expect(pages).toBe(18);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('A chat room');
});

test('the page against Rust is one click away, and it can say no', async ({ page }) => {
  await page.goto('/');
  await page
    .getByRole('navigation', { name: 'Main' })
    .getByRole('link', { name: 'When not' })
    .click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('When not to use Rust');
  await page.locator('#your-case').scrollIntoViewIfNeeded();
  await expect(page.getByText('No.', { exact: true })).toBeVisible();
});

const paths = [
  '/',
  '/demos/',
  '/learn/',
  '/learn/ownership/',
  '/learn/projects/todo/',
  '/when-not-to-use-rust/',
  '/sources/',
];
for (const path of paths) {
  for (const [width, colorScheme] of [
    [390, 'dark'],
    [1440, 'light'],
  ] as const) {
    test(`${path} at ${width} px, ${colorScheme}`, async ({ page }, info) => {
      await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
      await page.setViewportSize({ width, height: 900 });
      await page.goto(path);
      const demo = page.locator('[aria-label^="Demo:"]');
      for (const each of await demo.all()) {
        await each.scrollIntoViewIfNeeded();
        await expect(each.locator('[data-state="done"]').first()).toBeVisible();
      }
      const extra = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(extra).toBe(0);
      const { violations } = await new AxeBuilder({ page }).analyze();
      expect(violations.map(({ id, nodes }) => `${id}: ${nodes[0]?.html}`)).toEqual([]);
      await page.screenshot({ path: info.outputPath('page.png'), fullPage: true });
    });
  }
}
