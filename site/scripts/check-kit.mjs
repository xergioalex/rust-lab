/** The kit is copied to the sibling lab, so it cannot know about this language. */
import { existsSync, globSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const site = resolve(import.meta.dirname, '..');
/** What each lab has to give to the kit. */
const CONTRACT = [
  'brand.ts',
  'wings.ts',
  'visits.ts',
  'lessons.ts',
  'scenes/index.ts',
  'data/facts.json',
  'data/search.json',
  'data/twins.json',
  'generated/wasm.json',
  'styles/generated/brand.css',
];
const LANGUAGE = /\b(rust|rustc|cargo|crates?|ferris|blood)\b/i;
/** The highlighter and the reader of failures know several languages, and that is their work. */
const ALLOWED = [
  /^kit\/(brands|grammars)\//,
  /^kit\/components\/Source\.astro$/,
  /^kit\/bridge\/crash\.ts$/,
];

const problems = [];
const used = new Set();
for (const file of globSync('kit/**/*.{ts,mjs,svelte,astro,css}', { cwd: site })) {
  const text = readFileSync(resolve(site, file), 'utf8');
  text.split('\n').forEach((line, index) => {
    const where = `${file}:${index + 1}`;
    if (LANGUAGE.test(line) && !ALLOWED.some((each) => each.test(file))) {
      problems.push(`${where} names a language: ${line.trim()}`);
    }
    const [, needed] = line.match(/['"](?:@|(?:\.\.\/)+src)\/([^'"]+)['"]/) ?? [];
    if (!needed) return;
    used.add(needed);
    if (!CONTRACT.includes(needed)) problems.push(`${where} needs ${needed}, outside the contract`);
  });
}
for (const needed of CONTRACT) {
  if (!existsSync(resolve(site, 'src', needed))) problems.push(`src/${needed} does not exist`);
  if (!used.has(needed)) problems.push(`the kit no longer uses src/${needed}`);
}
for (const problem of problems) console.error(problem);
if (problems.length > 0) process.exit(1);
console.log(`ok the kit can be copied: it only needs ${CONTRACT.length} files of each lab`);
