import { expect, test } from '@playwright/test';

test('C gives the secrets away, and Rust does not', async ({ page }) => {
  await page.goto('/demos/memory-crime-scene/');
  const received = page.locator('.answer');
  await expect(received).toContainText('An honest visitor');
  await page.getByRole('slider').focus();
  await page.keyboard.press('End');
  await expect(received).toContainText('password=correct-horse-battery');
  await page.getByRole('button', { name: 'Rust', exact: true }).click();
  await expect(received).toContainText('Rust stopped the program');
  await expect(received).not.toContainText('password=');
  await page.getByRole('button', { name: 'Rust, careful' }).click();
  await expect(received).toContainText('I do not have that many letters.');
});

test('Ruff applies the safe fixes and leaves the others', async ({ page }) => {
  await page.goto('/demos/python-linter/');
  await expect(page.getByText('B006')).not.toHaveCount(0);
  await page.getByRole('button', { name: 'Apply the safe fixes' }).click();
  await expect(page.getByLabel('Python')).not.toHaveValue(/import os/);
  await expect(page.getByLabel('Python')).toHaveValue(/items=\[\]/);
  await expect(page.getByText('B006')).not.toHaveCount(0);
});

test('the calculator can say yes, with a lot of effort', async ({ page }) => {
  await page.goto('/demos/rewrite-calculator/');
  await expect(page.getByText('No.', { exact: true })).toBeVisible();
  for (const answer of [
    'It is slow',
    'Computing',
    'Many, from outside',
    'Several people',
    'C or C++',
    'Almost never',
  ]) {
    await page.getByRole('button', { name: answer, exact: true }).click();
  }
  await expect(page.getByText('Yes.', { exact: true })).toBeVisible();
});

for (const round of ['Planets', 'Primes', 'Sorting', 'Small talk']) {
  test(`both corners agree in ${round}`, async ({ page }) => {
    await page.goto('/demos/duel/');
    await expect(page.locator('[data-state="done"]')).toBeVisible();
    await page.getByRole('button', { name: round }).click();
    await page.getByRole('button', { name: 'I bet on Rust' }).click();
    const lanes = page.locator('.lanes');
    await expect(lanes).toContainText('Both gave the same answer.', { timeout: 25_000 });
    const text = (await lanes.innerText()).replaceAll('\n', ' | ');
    test.info().annotations.push({ type: 'pace', description: `${round}: ${text}` });
  });
}
