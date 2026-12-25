/** Walks every page with the Tab key alone, as somebody without a mouse would. */
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';

const paths = [...readFileSync('dist/sitemap-0.xml', 'utf8').matchAll(/<loc>([^<]+)<\/loc>/g)].map(
  ([, url]) => new URL(url as string).pathname,
);
const PARTS = 6;

/** Marks where the focus is. Says when the walk is over, or what is wrong with this stop. */
function visit(): { over: boolean; hidden?: string } {
  const here = document.activeElement;
  if (!here || here === document.body || here.hasAttribute('data-visited')) return { over: true };
  here.setAttribute('data-visited', '');
  // Some controls paint the focus on the box that holds them.
  const seen = [here, here.parentElement, here.nextElementSibling].some((element) => {
    if (!element) return false;
    const { outlineStyle, outlineWidth, boxShadow } = getComputedStyle(element);
    return (outlineStyle !== 'none' && outlineWidth !== '0px') || boxShadow !== 'none';
  });
  return seen ? { over: false } : { over: false, hidden: here.outerHTML.slice(0, 160) };
}

/** Controls that the walk never reached. Arrow keys move inside a group, so one of them is enough. */
function missed(): string[] {
  const controls =
    'a[href], button:enabled, input:enabled, select:enabled, textarea:enabled, summary, [tabindex="0"]';
  return [...document.querySelectorAll<HTMLElement>(controls)]
    .filter((element) => !element.hasAttribute('data-visited') && element.checkVisibility())
    .filter((element) => !element.closest('[inert], [aria-hidden="true"]') && element.tabIndex >= 0)
    .filter(
      (element) =>
        !(element instanceof HTMLInputElement && element.type === 'radio') ||
        !document.querySelector(`input[name="${CSS.escape(element.name)}"][data-visited]`),
    )
    .map((element) => element.outerHTML.slice(0, 160));
}

for (let part = 0; part < PARTS; part += 1) {
  test(`the Tab key reaches everything, part ${part + 1}`, async ({ page }) => {
    test.setTimeout(60_000);
    await page.emulateMedia({ reducedMotion: 'reduce' });
    for (const path of paths.filter((_, index) => index % PARTS === part)) {
      await page.goto(path);
      for (const demo of await page.locator('section[aria-label^="Demo:"]').all()) {
        await demo.scrollIntoViewIfNeeded();
        await expect(demo.locator('[data-state="done"]').first(), path).toBeVisible({
          timeout: 15_000,
        });
      }
      // The other controls answer when the page has woken up.
      await expect(page.locator('astro-island[ssr]:not([client="visible"])')).toHaveCount(0);
      // A scene brings its controls when its engine is ready.
      if ((await page.locator('.theatre').count()) > 0)
        await expect(page.locator('canvas.ready')).toBeVisible({ timeout: 20_000 });
      const hidden: string[] = [];
      for (let stops = 0; stops < 500; stops += 1) {
        await page.keyboard.press('Tab');
        const stop = await page.evaluate(visit);
        if (stop.over) break;
        if (stop.hidden) hidden.push(stop.hidden);
      }
      expect(hidden, `${path} shows where the focus is`).toEqual([]);
      expect(await page.evaluate(missed), `${path} is complete`).toEqual([]);
    }
  });
}
