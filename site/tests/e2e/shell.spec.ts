import { expect, test } from '@playwright/test';

test.beforeEach(({ page }) => {
  page.on('pageerror', (error) => {
    throw error;
  });
  page.on('console', (message) => {
    if (message.type() === 'error') throw new Error(message.text());
  });
});

const answer = '[data-output]';

test('Rust answers from WebAssembly, and its code is on the page', async ({ page }) => {
  await page.goto('/demos/hello-rust/');
  await page.getByLabel('Your name').fill('Zoë');
  await expect(page.locator(answer)).toHaveText(
    'Hello, Zoë! You are 3 letters long and weigh 4 bytes.',
  );
  await expect(page.getByRole('region', { name: /Source code/ })).toContainText('pub fn greet');
  await expect(page.getByText(/Live: rustc 1\.\d+\.\d+ in WebAssembly/)).toBeVisible();
});

test('a panic is explained, and the next letter works', async ({ page }) => {
  await page.goto('/demos/hello-rust/');
  await page.getByRole('button', { name: 'A very long name' }).click();
  const outcome = page.locator('[data-state="crash"]');
  await expect(outcome).toContainText('41 letters? I can only greet 40');
  await expect(outcome).toContainText(/lib\.rs:\d+/);
  await page.getByLabel('Your name').fill('Ana');
  await expect(page.locator(answer)).toContainText('Hello, Ana!');
});

test('the keyboard is enough', async ({ page }) => {
  await page.goto('/demos/hello-rust/');
  await expect(page.locator(answer)).toBeVisible();
  await page.keyboard.press('Tab');
  await expect(page.getByRole('link', { name: 'Skip to content' })).toBeFocused();
  const name = page.getByLabel('Your name');
  await name.focus();
  await page.keyboard.press('ControlOrMeta+a');
  await page.keyboard.type('rrf');
  await expect(page.locator(answer)).toContainText('Hello, rrf!');
  await page.getByRole('region', { name: 'Demo: Hello, Rust' }).focus();
  await page.keyboard.press('r');
  await expect(name).toHaveValue('José');
});

test('without WebAssembly the page still explains itself', async ({ page }) => {
  await page.addInitScript(() => {
    Reflect.deleteProperty(globalThis, 'WebAssembly');
  });
  await page.goto('/demos/hello-rust/');
  await expect(page.getByText('WebAssembly turned off')).toBeVisible();
  await expect(page.getByRole('region', { name: /Source code/ })).toBeVisible();
});

test('the catalogue finds a demo by its words', async ({ page }) => {
  await page.goto('/demos/');
  const search = page.getByLabel('Search the demos');
  await search.fill('BYTES letters');
  await expect(page.getByRole('link', { name: 'Hello, Rust' }).last()).toBeVisible();
  await search.fill('nothing like this');
  await expect(page.getByText('No demo matches')).toBeVisible();
});

test('what you type before the page wakes up is not lost', async ({ page }) => {
  await page.route(/Catalogue.*\.js/, async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 1000));
    await route.continue();
  });
  await page.goto('/demos/', { waitUntil: 'commit' });
  await page.getByLabel('Search the demos').fill('nothing like this');
  await expect(page.getByText('No demo matches')).toBeVisible();
});

for (const width of [390, 1440]) {
  for (const colorScheme of ['light', 'dark'] as const) {
    test(`fits ${width} px in ${colorScheme}`, async ({ page }, info) => {
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height: 900 });
      await page.goto('/demos/hello-rust/');
      await expect(page.locator(answer)).toBeVisible();
      const extra = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(extra).toBe(0);
      await page.screenshot({ path: info.outputPath('page.png'), fullPage: true });
    });
  }
}
