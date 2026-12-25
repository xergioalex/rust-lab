/**
 * Takes the pictures of the lab from the built pages: node scripts/og-images.mjs [slug…]
 * `public/previews` is for the cards, and `public/og` for whoever shares a link.
 */
import { spawn } from 'node:child_process';
import { globSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium } from '@playwright/test';
import { ogName } from '../kit/agents/og.mjs';
import { brand } from '../src/brand.ts';

const site = resolve(import.meta.dirname, '..');
const only = process.argv.slice(2);
const wanted = (path) => only.length === 0 || only.includes(ogName(path).replace('demos-', ''));
const port = 4462;
const address = `http://localhost:${port}`;
const css = readFileSync(resolve(site, 'src/styles/generated/brand.css'), 'utf8');
const mark = readFileSync(resolve(site, 'public/favicon.svg'), 'utf8');
const plain = (text) => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;');
const search = JSON.parse(readFileSync(resolve(site, 'src/data/search.json'), 'utf8'));
/** Some demos are more interesting after the first touch. */
const TOUCH = {
  '/demos/duel/': async (stage) => {
    await stage.getByRole('button', { name: 'I bet on Rust' }).click();
    await stage.getByText('Both gave the same answer').waitFor();
  },
  '/demos/memory-crime-scene/': async (stage) => {
    await stage.getByRole('slider').press('End');
  },
};
async function intro(page, path) {
  const first = page.locator('h1 + p');
  return (await first.count()) > 0 ? first.innerText() : search[path].description;
}
const data = (jpeg) => `data:image/jpeg;base64,${jpeg.toString('base64')}`;

const font = readFileSync(
  resolve(site, 'node_modules/@fontsource-variable/inter/files/inter-latin-wght-normal.woff2'),
  'base64',
);
const card = (title, idea, picture) => `<!doctype html><html><style>${css}
  @font-face { font-family: Inter; font-weight: 100 900; src: url(data:font/woff2;base64,${font}); }
  * { box-sizing: border-box; margin: 0; }
  body { inline-size: 1200px; block-size: 630px; overflow: hidden; position: relative; background: var(--tx-background); color: var(--tx-foreground); font-family: Inter, system-ui, sans-serif; }
  main { position: absolute; inset: 56px auto 56px 64px; inline-size: ${picture ? 470 : 1000}px; display: flex; flex-direction: column; gap: 24px; }
  h1 { font-size: ${picture ? 54 : 76}px; line-height: 1.08; letter-spacing: -0.02em; text-wrap: balance; }
  p { font-size: ${picture ? 25 : 32}px; line-height: 1.4; color: var(--tx-muted-foreground); }
  footer { margin-block-start: auto; display: flex; gap: 14px; align-items: center; font-size: 26px; font-weight: 700; }
  footer svg { inline-size: 44px; }
  img { position: absolute; inset-inline-start: 580px; inset-block-start: 84px; block-size: 462px; border-radius: 18px; border: 2px solid var(--tx-border); }
</style><main><h1>${plain(title)}</h1><p>${plain(idea)}</p><footer>${mark}${plain(brand.name)}</footer></main>${picture ? `<img src="${data(picture)}">` : ''}</html>`;

const server = spawn(
  'pnpm',
  ['exec', 'astro', 'preview', '--port', String(port), '--ignore-lock'],
  {
    cwd: site,
    detached: true,
    stdio: ['ignore', 'ignore', 'inherit'],
  },
);
try {
  for (let tries = 0; ; tries += 1) {
    if (
      await fetch(address).then(
        (r) => r.ok,
        () => false,
      )
    )
      break;
    if (tries > 60) throw new Error('The preview did not start');
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  mkdirSync(resolve(site, 'public/og'), { recursive: true });
  mkdirSync(resolve(site, 'public/previews'), { recursive: true });
  const browser = await chromium.launch();
  const context = await browser.newContext({
    colorScheme: 'dark',
    reducedMotion: 'reduce',
    viewport: { width: 780, height: 1000 },
  });
  const paths = globSync('**/index.html', { cwd: resolve(site, 'dist') })
    .map((file) => `/${file.replace(/index\.html$/, '')}`)
    .filter(wanted);
  const work = async () => {
    const page = await context.newPage();
    const canvas = await context.newPage();
    await canvas.setViewportSize({ width: 1200, height: 630 });
    for (let path = paths.pop(); path; path = paths.pop()) {
      await page.goto(address + path);
      const title = await page.locator('h1').innerText();
      const idea = await intro(page, path);
      let picture;
      if (/^\/demos\/./.test(path)) {
        const stage = page.locator('section[aria-label^="Demo:"]');
        await stage.locator('[data-state="done"]').first().waitFor();
        await TOUCH[path]?.(stage);
        await page.waitForTimeout(400);
        const picked = stage.locator('canvas, svg[role="img"]').first();
        const large = (await picked.count()) > 0 ? await picked.boundingBox() : null;
        const box =
          large && large.width > 400 && large.height > 250 ? large : await stage.boundingBox();
        const width = Math.min(box.width, 736);
        const clip = { x: box.x, y: box.y, width, height: Math.min(box.height, (width * 9) / 16) };
        picture = await page.screenshot({ type: 'jpeg', quality: 78, clip, fullPage: true });
        writeFileSync(resolve(site, `public/previews/${ogName(path).slice(6)}.jpg`), picture);
      }
      const poster = path.match(/^\/scenes\/(.+)\/$/)?.[1];
      if (poster) picture = readFileSync(resolve(site, `public/posters/${poster}.jpg`));
      await canvas.setContent(card(title, idea, picture));
      await canvas.evaluate(() => document.fonts.ready);
      const image = await canvas.screenshot({ type: 'jpeg', quality: 82 });
      writeFileSync(resolve(site, `public/og/${ogName(path)}.jpg`), image);
    }
  };
  const total = paths.length;
  await Promise.all([work(), work(), work(), work()]);
  await browser.close();
  console.log(`${total} pictures`);
} finally {
  // Already closed if it could not start: do not hide the first error with a second one.
  if (server.exitCode === null) process.kill(-server.pid);
}
