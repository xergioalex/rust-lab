/**
 * Reads the built pages that make claims. Every number needs a recorded fact
 * (`data-fact`) that contains it, or has to be ours (`data-own`).
 * node scripts/check-claims.mjs [--ledger <file>] compares the facts with the research notes too.
 */
import { globSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { Window } from 'happy-dom';

const site = resolve(import.meta.dirname, '..');
const read = (path) => readFileSync(resolve(site, path), 'utf8');
const facts = JSON.parse(read('src/data/facts.json'));
const PAGES = ['index.html', 'when-not-to-use-rust/index.html', 'learn/index.html'];
const NUMBER = /\d(?:[\d,]*\d)?(?:\.\d+)?/g;
const HIDDEN_NUMBER =
  /\b(?:hundreds?|thousands?|millions?|billions?|trillions?|percent|twice|half of|\w+ times (?:faster|less|more|smaller))\b/i;

const problems = [];
const cited = new Set();
const window = new Window({ settings: { disableJavaScriptEvaluation: true } });

/** Returns the problems of one page. */
function inspect(name, html) {
  const found = [];
  const { document } = window;
  document.write('<!doctype html><html><body></body></html>');
  document.body.innerHTML = html.slice(html.indexOf('<main'), html.indexOf('</main>'));
  for (const each of document.querySelectorAll('[data-fact]')) {
    const id = each.getAttribute('data-fact');
    const fact = facts[id];
    cited.add(id);
    if (!fact) {
      found.push(`${name}: ${id} is not a recorded fact`);
      continue;
    }
    each.querySelector('.source')?.remove();
    const known = `${fact.date} ${fact.fact}`.match(NUMBER) ?? [];
    for (const number of each.textContent.match(NUMBER) ?? []) {
      if (!known.includes(number)) found.push(`${name}: ${id} does not say ${number}`);
    }
  }
  for (const each of document.querySelectorAll(
    '[data-fact], [data-own], astro-island, script, style, pre, noscript',
  )) {
    each.remove();
  }
  const rest = document.body.textContent.replace(/\s+/g, ' ');
  for (const match of [
    ...rest.matchAll(NUMBER),
    ...rest.matchAll(new RegExp(HIDDEN_NUMBER, 'gi')),
  ]) {
    found.push(
      `${name}: “…${rest.slice(Math.max(0, match.index - 40), match.index + 30)}…” has no source`,
    );
  }
  return found;
}

const broken =
  '<main><p>It is 90% better, and 3 times faster.</p><p data-fact="R13">Around 71%</p></main>';
if (inspect('self-test', broken).length < 3) problems.push('The checker lets false claims pass');
cited.clear();

for (const page of PAGES) problems.push(...inspect(page, read(`dist/${page}`)));
for (const id of Object.keys(facts)) {
  if (!cited.has(id)) problems.push(`${id} is recorded, and no page uses it`);
}

const { brand } = await import('../src/brand.ts');
const demos = globSync('demos/*/index.html', { cwd: resolve(site, 'dist') }).length;
for (const text of [brand.title, brand.description]) {
  for (const number of text.match(NUMBER) ?? []) {
    if (Number(number) !== demos)
      problems.push(`brand.ts says ${number}, and there are ${demos} demos`);
  }
}

const at = process.argv.indexOf('--ledger');
if (at > 0) {
  const ledger = readFileSync(process.argv[at + 1], 'utf8');
  for (const [id, { date, fact, href }] of Object.entries(facts)) {
    if (!ledger.includes(`| ${id} | ${date} | ${fact} | P | ${href} |`)) {
      problems.push(`${id} is not the same as in the research notes`);
    }
  }
}

for (const problem of problems) console.error(problem);
if (problems.length > 0) process.exit(1);
console.log(`ok ${cited.size} facts, and every number of ${PAGES.length} pages has its source`);
