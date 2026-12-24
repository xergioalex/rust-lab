import { createHash } from 'node:crypto';
import { expect, type Page, test } from '@playwright/test';

const pixels = async (page: Page) =>
  createHash('sha1')
    .update(
      await page
        .locator('canvas')
        .first()
        .evaluate((c: HTMLCanvasElement) => c.toDataURL()),
    )
    .digest('hex');

for (const slug of ['game-of-life', 'falling-sand', 'boids', 'ray-tracer']) {
  test(`${slug} moves, pauses and runs at a good pace on a slow computer`, async ({
    page,
    browserName,
  }) => {
    test.skip(browserName !== 'chromium', 'Only Chromium can pretend to be slow');
    await page.goto(`/demos/${slug}/`);
    await expect(page.locator('[data-state="done"]')).toBeVisible();
    const first = await pixels(page);
    await expect.poll(() => pixels(page)).not.toBe(first);

    const session = await page.context().newCDPSession(page);
    await session.send('Emulation.setCPUThrottlingRate', { rate: 4 });
    await page.waitForTimeout(1500);
    const pictures = await page.evaluate(
      () =>
        new Promise<number>((resolve) => {
          let count = 0;
          const start = performance.now();
          requestAnimationFrame(function next(now) {
            count += 1;
            if (now - start < 1500) requestAnimationFrame(next);
            else resolve((count * 1000) / (now - start));
          });
        }),
    );
    test
      .info()
      .annotations.push({ type: 'pace', description: `${slug} ${pictures.toFixed(0)} per second` });
    expect(pictures).toBeGreaterThan(12);
    await session.send('Emulation.setCPUThrottlingRate', { rate: 1 });

    await page.getByRole('button', { name: 'Pause' }).click();
    const quiet = await pixels(page);
    await page.waitForTimeout(200);
    expect(await pixels(page)).toBe(quiet);
  });
}

test('fire answers to the hand and to the keyboard', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/demos/falling-sand/');
  await expect(page.locator('[data-state="done"]')).toBeVisible();
  const before = await pixels(page);
  await page.locator('canvas').click({ position: { x: 60, y: 40 } });
  const after = await pixels(page);
  expect(after).not.toBe(before);
  await page.locator('canvas').press('ArrowRight');
  await page.locator('canvas').press('Space');
  expect(await pixels(page)).not.toBe(after);
});

test('the zoom goes in and comes back', async ({ page }) => {
  await page.goto('/demos/mandelbrot/');
  await expect(page.locator('[data-state="done"]')).toBeVisible();
  await page.locator('canvas').click({ position: { x: 200, y: 100 } });
  await expect(page.getByText('2 times closer')).toBeVisible();
  await page.getByRole('button', { name: 'Farther' }).click();
  await expect(page.getByText('1 times closer')).toBeVisible();
});
