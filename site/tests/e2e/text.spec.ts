import { expect, test } from '@playwright/test';

test('a large CSV file is filtered and sorted', async ({ page }) => {
  await page.goto('/demos/csv-explorer/');
  await page.getByRole('button', { name: '200,000 rows' }).click();
  await expect(page.getByText('200,000 of 200,000 rows')).toBeVisible();
  await page.getByLabel('Keep the rows with').fill('pereira');
  await expect(page.getByText('28,600 of 200,000 rows')).toBeVisible();
  await page.getByRole('button', { name: /^temperature/ }).click();
  await expect(page.getByRole('row').nth(1)).toContainText('-5.0');
});

test('the visitor can open a file', async ({ page }) => {
  await page.goto('/demos/csv-explorer/');
  await expect(page.locator('[data-state="done"]')).toBeVisible();
  const buffer = Buffer.from('a,b\n1,"x, y"');
  await page
    .locator('input[type="file"]')
    .setInputFiles({ name: 'my.csv', mimeType: 'text/csv', buffer });
  await expect(page.getByRole('cell', { name: 'x, y' })).toBeVisible();
});

test('the trap pattern slows JavaScript down and not Rust', async ({ page }) => {
  await page.goto('/demos/regex-lab/');
  await expect(page.locator('[data-state="done"]')).toBeVisible();
  await page.getByRole('button', { name: 'Race JavaScript and Rust' }).click();
  await expect(page.getByRole('button', { name: 'Race JavaScript and Rust' })).toBeEnabled();
  const last = await page.locator('tbody tr').last().innerText();
  const [, js = 0, rust = 0] = last.match(/[\d.]+/g)?.map(Number) ?? [];
  test.info().annotations.push({ type: 'race', description: last });
  expect(js).toBeGreaterThan(rust);
});

test('hostile Markdown does not run', async ({ page }) => {
  await page.goto('/demos/markdown-live/');
  await page.evaluate(() => Object.assign(window, { attacked: false }));
  const attack = [
    '<img src=x onerror="window.attacked=true">',
    '<script>window.attacked=true</script>',
    '[prize](javascript:window.attacked=true)',
    '[prize](java&#9;script:window.attacked=true)',
  ].join('\n\n');
  await page.getByRole('textbox', { name: 'Markdown' }).fill(attack);
  const paper = page.locator('.paper');
  await expect(paper.getByRole('link')).toHaveCount(2);
  for (const link of await paper.getByRole('link').all()) await link.click();
  await expect(paper.locator('img, script')).toHaveCount(0);
  expect(await page.evaluate(() => 'attacked' in window && window.attacked)).toBe(false);
});
