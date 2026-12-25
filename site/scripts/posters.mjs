/**
 * Photographs every scene for the home page. It needs a server and Chrome with a graphics card.
 *
 *   node scripts/posters.mjs                 all, to public/posters
 *   SHOTS=dir node scripts/posters.mjs fever 2 6 12    looks at one scene in several seconds
 */
import { mkdirSync } from 'node:fs';
import { chromium } from '@playwright/test';

const plan = JSON.parse(process.env.PLAN ?? 'null') ?? (await import('./posters.plan.mjs')).default;
const [only, ...seconds] = process.argv.slice(2);
const folder = process.env.SHOTS ?? 'public/posters';
const base = process.env.BASE ?? 'http://localhost:4460';
const [width, height] = (process.env.SIZE ?? '1600x900').split('x').map(Number);
mkdirSync(folder, { recursive: true });
const browser = await chromium.launch({
  executablePath: process.env.CHROME ?? '/usr/bin/google-chrome-stable',
  args: ['--use-angle=gl-egl', '--ignore-gpu-blocklist', '--enable-gpu'],
});
for (const [name, wait] of Object.entries(plan)) {
  if (only && !only.split(',').includes(name)) continue;
  const page = await browser.newPage({
    viewport: { width, height },
    hasTouch: width < 700,
    isMobile: width < 700,
  });
  page.on('pageerror', (error) => console.log(name, error.message));
  page.on('console', (m) => m.type() === 'error' && console.log(name, m.text()));
  await page.goto(`${base}/scenes/${name}/`);
  await page.waitForSelector('canvas.ready, .problem', { timeout: 20000 });
  if (seconds.length) {
    let past = 0;
    for (const second of seconds.map(Number)) {
      await page.waitForTimeout((second - past) * 1000);
      past = second;
      await page.screenshot({
        path: `${folder}/${name}-${width}-${second}.jpg`,
        type: 'jpeg',
        quality: 82,
      });
    }
    console.log(name, (await page.locator('.facts').innerText()).replaceAll('\n', ' '));
  } else {
    await page.waitForTimeout(wait);
    await page.addStyleTag({
      content: '.deck,.hint,.view,.top,.theatre::before{display:none!important}',
    });
    await page
      .locator('.theatre')
      .screenshot({ path: `${folder}/${name}.jpg`, type: 'jpeg', quality: 80 });
  }
  await page.close();
}
await browser.close();
