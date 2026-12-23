/** Opens every demo of a wing as a visitor would: WING=hello pnpm test:e2e demos */
import { globSync } from 'node:fs';
import { basename, dirname } from 'node:path';
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

const wing = process.env.WING ?? '*';
const slugs = globSync(`src/demos/${wing}/*/meta.ts`).map((file) => basename(dirname(file)));

test('the wing has demos', () => {
  expect(slugs.length).toBeGreaterThan(0);
});

const looks = [
  { width: 390, colorScheme: 'dark' },
  { width: 1440, colorScheme: 'light' },
] as const;

for (const slug of slugs) {
  for (const { width, colorScheme } of looks) {
    test(`${slug} at ${width} px, ${colorScheme}`, async ({ page }, info) => {
      const errors: string[] = [];
      page.on('pageerror', (error) => errors.push(error.message));
      page.on('console', (message) => {
        if (message.type() === 'error') errors.push(message.text());
      });
      await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
      await page.setViewportSize({ width, height: 900 });
      await page.goto(`/demos/${slug}/`);
      const stage = page.getByRole('region', { name: /^Demo:/ });
      await expect(stage.locator('[data-state="done"]').first()).toBeVisible();
      await expect(stage.locator('[data-state="waiting"]')).toHaveCount(0);
      await expect(stage.locator('[data-state="crash"]')).toHaveCount(0);
      const extra = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(extra, 'nothing is wider than the screen').toBe(0);
      await stage.screenshot({ path: info.outputPath('stage.png') });
      const { violations } = await new AxeBuilder({ page }).analyze();
      expect(violations.map((v) => `${v.id}: ${v.nodes[0]?.html}`)).toEqual([]);
      expect(errors).toEqual([]);
    });
  }
}
