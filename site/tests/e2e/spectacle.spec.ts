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

const ready = async (page: Page, slug: string) => {
  await page.goto(`/demos/${slug}/`);
  await expect(page.locator('[data-state="done"]').first()).toBeVisible();
};

for (const slug of ['galaxy', 'reaction-diffusion', 'spring-lab', 'oxide-breaker']) {
  test(`${slug} pauses and runs at a good pace on a slow computer`, async ({
    page,
    browserName,
  }) => {
    test.skip(browserName !== 'chromium', 'Only Chromium can pretend to be slow');
    await ready(page, slug);
    const session = await page.context().newCDPSession(page);
    await session.send('Emulation.setCPUThrottlingRate', { rate: 4 });
    await page.waitForTimeout(1000);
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

test('a finished game can be seen again with the same score', async ({ page }) => {
  // Without a graphics card the second game runs at half its speed and takes a minute.
  test.setTimeout(240_000);
  await ready(page, 'oxide-breaker');
  const board = page.locator('canvas').first();
  await board.scrollIntoViewIfNeeded();
  const box = await board.boundingBox();
  if (!box) throw new Error('The game has no size');
  const y = box.y + 100;
  const over = page.getByText('No lives left.');
  // Three times: launch from the center and run away to the corner.
  for (let i = 0; i < 25 && !(await over.isVisible()); i++) {
    await page.mouse.move(box.x + box.width / 2, y);
    await page.waitForTimeout(350);
    await page.mouse.down();
    await page.waitForTimeout(60);
    await page.mouse.up();
    await page.mouse.move(box.x + 2, y);
    await page.waitForTimeout(900);
  }
  await expect(over).toBeVisible();
  await page.getByRole('button', { name: 'Watch it again' }).click();
  await expect(page.getByText('You are watching your last game.')).toBeVisible();
  await expect(page.getByText('The same score, point by point.')).toBeVisible({ timeout: 120_000 });
});

test('the synthesizer plays a note and a melody, and stops', async ({ page }) => {
  await page.addInitScript(() => {
    const original = AudioBufferSourceNode.prototype.start;
    const heard: number[] = [];
    Object.assign(window, { heard });
    AudioBufferSourceNode.prototype.start = function (...args) {
      heard.push(Math.max(...(this.buffer?.getChannelData(0).slice(0, 40_000) ?? [0])));
      original.apply(this, args);
    };
  });
  await ready(page, 'synth');
  const heard = () => page.evaluate(() => (window as unknown as { heard: number[] }).heard);
  expect(await heard()).toEqual([]);
  await page.getByRole('button', { name: 'A', exact: true }).click();
  await expect.poll(async () => (await heard())[0] ?? 0).toBeGreaterThan(0.05);
  await page.getByRole('button', { name: 'Play the melody' }).click();
  await page.getByRole('button', { name: 'Stop' }).click();
  await expect(page.getByRole('button', { name: 'Play the melody' })).toBeVisible();
  expect(await heard()).toHaveLength(2);
});
