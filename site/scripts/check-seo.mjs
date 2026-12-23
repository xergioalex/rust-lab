/** Checks what search engines and agents receive, page by page, in the built site. */
import { existsSync, globSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { Window } from 'happy-dom';
import { twinOf } from '../kit/agents/markdown.mjs';
import { ogName } from '../kit/agents/og.mjs';
import { brand } from '../src/brand.ts';

const site = resolve(import.meta.dirname, '..');
const dist = resolve(site, 'dist');
const read = (path) => readFileSync(resolve(dist, path), 'utf8');
const has = (path) => existsSync(resolve(dist, `.${path}`));
const problems = [];
const seen = new Map();
const { document } = new Window({ settings: { disableJavaScriptEvaluation: true } });
const pages = globSync('**/index.html', { cwd: dist }).sort();
const robots = read('robots.txt');
const sitemap = read('sitemap-0.xml');
const index = read('llms.txt');
const policy = read('_headers');
const squash = (text) => text.replace(/\s+/g, ' ').trim();

/** Every text of the structured data has to be on the page. */
function visible(data, text, report) {
  for (const key of ['name', 'headline', 'text']) {
    if (typeof data[key] === 'string' && !text.includes(squash(data[key]))) {
      report(`JSON-LD says “${data[key].slice(0, 50)}”, and the page does not`);
    }
  }
  for (const value of Object.values(data)) {
    for (const each of [value].flat()) {
      if (each && typeof each === 'object') visible(each, text, report);
    }
  }
}

for (const file of pages) {
  const path = `/${file.replace(/index\.html$/, '')}`;
  const report = (reason) => problems.push(`${path}: ${reason}`);
  const html = read(file);
  document.write('<!doctype html>');
  document.documentElement.innerHTML = html.slice(
    html.indexOf('<head'),
    html.lastIndexOf('</html>'),
  );
  const get = (selector, name = 'content') =>
    document.querySelector(selector)?.getAttribute(name) ?? '';
  const title = document.querySelector('title')?.textContent ?? '';
  const description = get('meta[name="description"]');
  if (title.length < 50 || title.length > 60) report(`title with ${title.length} characters`);
  if (description.length < 130 || description.length > 160) {
    report(`description with ${description.length} characters`);
  }
  for (const text of [title, description]) {
    if (seen.has(text)) report(`repeats the text of ${seen.get(text)}`);
    seen.set(text, path);
  }
  const url = new URL(path, brand.site).href;
  if (get('link[rel="canonical"]', 'href') !== url) report('wrong canonical');
  if (get('meta[property="og:url"]') !== url) report('wrong og:url');
  const image = `/og/${ogName(path)}.jpg`;
  if (get('meta[property="og:image"]') !== brand.site + image) report('wrong og:image');
  if (!has(image)) report(`${image} does not exist`);
  if (document.querySelectorAll('h1').length !== 1) report('needs exactly one h1');
  let level = 1;
  for (const { tagName } of document.querySelectorAll('h1, h2, h3, h4, h5, h6')) {
    if (Number(tagName[1]) > level + 1) report(`jumps from h${level} to ${tagName.toLowerCase()}`);
    level = Number(tagName[1]);
  }
  for (const picture of document.querySelectorAll('img')) {
    if (!picture.hasAttribute('alt')) report(`a picture without alt: ${picture.src}`);
  }

  const twin = twinOf(path);
  if (get('link[rel="alternate"][type="text/markdown"]', 'href') !== twin)
    report('no Markdown link');
  if (!has(twin)) report(`${twin} does not exist`);
  else if (!/^# /m.test(read(`.${twin}`))) report(`${twin} has no title`);
  if (!index.includes(brand.site + twin) && path !== '/learn/' && path !== '/demos/') {
    report('is not in llms.txt');
  }
  if (!sitemap.includes(`<loc>${url}</loc>`)) report('is not in the sitemap');

  for (const link of document.querySelectorAll('a[href]')) {
    const { origin, pathname, hash } = new URL(link.getAttribute('href'), url);
    if (origin !== new URL(brand.site).origin) continue;
    const target = pathname.endsWith('/') ? `${pathname}index.html` : pathname;
    if (!has(target)) report(`links to ${pathname}, which does not exist`);
    else if (hash && !read(`.${target}`).includes(`id="${hash.slice(1)}"`)) {
      report(`links to ${pathname}${hash}, and that part does not exist`);
    }
  }
  const data = [...document.querySelectorAll('script[type="application/ld+json"]')];
  if (data.length === 0) report('has no structured data');
  for (const each of data) each.remove();
  for (const each of document.querySelectorAll('script, style')) each.remove();
  const text = squash(document.body.textContent);
  for (const each of data) {
    const parsed = JSON.parse(each.textContent);
    if (!parsed['@type'] || parsed['@context'] !== 'https://schema.org')
      report('JSON-LD without type');
    if (parsed['@type'] !== 'BreadcrumbList') visible(parsed, text, report);
  }
}

const check = (condition, reason) => condition || problems.push(reason);
const catalog = JSON.parse(read('.well-known/ai-catalog.json'));
for (const { url } of catalog.entries) check(has(new URL(url).pathname), `${url} does not exist`);
check(robots.includes(`${brand.site}/sitemap-index.xml`), 'robots.txt does not name the sitemap');
check(
  JSON.parse(read('demos.json')).demos.length ===
    pages.filter((p) => /^demos\/./.test(p) && p !== 'demos/index.html').length,
  'demos.json is not complete',
);
check(!/script-src[^;]*'unsafe-inline'/.test(policy), 'the policy allows any inline script');
check(!/'unsafe-eval'/.test(policy.replaceAll('wasm-unsafe-eval', '')), 'the policy allows eval');
check(sitemap.includes('<lastmod>'), 'the sitemap has no dates');

for (const problem of problems) console.error(problem);
if (problems.length > 0) process.exit(1);
console.log(`ok ${pages.length} pages: titles, pictures, data, links, Markdown and policy`);
