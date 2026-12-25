import { expect, test } from '@playwright/test';

test('a photo is opened, turned gray and saved', async ({ page }) => {
  await page.goto('/demos/image-darkroom/');
  const photo = page.getByRole('img', { name: /developed/ });
  await expect(photo).toHaveJSProperty('naturalWidth', 960);
  await page.getByText('PNG', { exact: true }).click();
  await expect(page.getByRole('link', { name: 'Save it' })).toHaveAttribute(
    'download',
    'darkroom.png',
  );
  const buffer = Buffer.from('not a photo');
  await page
    .locator('input[type="file"]')
    .setInputFiles({ name: 'x.png', mimeType: 'image/png', buffer });
  await expect(page.getByText('That file did not open')).toBeVisible();
});

test('Rust and the browser agree on the drawing', async ({ page }) => {
  await page.goto('/demos/svg-raster/');
  const difference = async () =>
    Number((await page.getByText(/of the pixels are clearly/).innerText()).match(/[\d.]+/)?.[0]);
  await expect.poll(difference).toBeLessThan(3);
  test.info().annotations.push({ type: 'beach', description: `beach ${await difference()}%` });
  await page.getByRole('button', { name: 'Not closed' }).click();
  await expect(page.getByText('SVG data parsing failed')).toBeVisible();
});

test('the hand-made format needs repetitions', async ({ page }) => {
  await page.goto('/demos/compression-arena/');
  const runs = page.locator('.lane').first();
  await expect(runs).toContainText('676 bytes');
  await page.getByRole('button', { name: 'Only one letter' }).click();
  await expect(runs).toContainText('16 bytes');
});
