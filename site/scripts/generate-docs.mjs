/** Writes the docs that repeat the registry: node scripts/generate-docs.mjs [--check] */
import { existsSync, globSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { brand } from '../src/brand.ts';
import { wings } from '../src/wings.ts';

const site = resolve(import.meta.dirname, '..');
const root = resolve(site, '..');
const check = process.argv.includes('--check');
const metas = await Promise.all(
  globSync('src/demos/*/*/meta.ts', { cwd: site }).map(
    async (file) => (await import(resolve(site, file))).meta,
  ),
);
const own = (wing) => metas.filter((m) => m.wing === wing.slug).sort((a, b) => a.order - b.order);
const cell = (text) => text.replaceAll('|', '\\|');
const note = '<!-- Written by site/scripts/generate-docs.mjs. Do not edit it by hand. -->';

const demos = `# The demos

${note}

${metas.length} demos in ${wings.length} themes. “Live” runs Rust in your browser. “Recorded” shows what the real tools answered.

${wings
  .map(
    (wing) => `## ${wing.title}

${wing.idea}

| Demo | Idea | Kind |
|---|---|---|
${own(wing)
  .map(
    (m) =>
      `| [${cell(m.title)}](../demos/${m.wing}/${m.slug}) | ${cell(m.idea)} | ${m.kind === 'live' ? 'Live' : 'Recorded'} |`,
  )
  .join('\n')}
`,
  )
  .join('\n')}`;

const libraries = readFileSync(resolve(site, 'public/licenses.txt'), 'utf8')
  .split('\n')
  .map((line) => line.split(' | '))
  .filter((parts) => parts.length === 4 && /^\S+ \d/.test(parts[0]));
const credits = `# Libraries and licenses

${note}

The demos stand on the work of many people. These ${libraries.length} Rust libraries travel inside the
WebAssembly modules, and none was modified. The complete texts of the licenses are in
[\`site/public/licenses.txt\`](../site/public/licenses.txt), which the website also serves.

The interface is made with [Texuli](https://texuli.com), [Astro](https://astro.build) and
[Svelte](https://svelte.dev). The letters are [Inter](https://rsms.me/inter/) and
[JetBrains Mono](https://www.jetbrains.com/lp/mono/), both with the SIL Open Font License 1.1.

The text of *Don Quijote* is in the public domain and comes from
[Project Gutenberg](https://www.gutenberg.org/ebooks/2000). The sounds of the scenes and
the drawings of the themes were made with generative models, and they are part of this repository.

| Library | License | Source |
|---|---|---|
${libraries.map(([name, license, source]) => `| ${name} | ${cell(license)} | ${source} |`).join('\n')}
`;

const table = `| Theme | Demos | Idea |
|---|---|---|
${wings.map((wing) => `| ${wing.title} | ${own(wing).length} | ${wing.idea} |`).join('\n')}`;
const between = (text, name, value) => {
  const pattern = new RegExp(`(<!-- ${name} -->)[\\s\\S]*?(<!-- /${name} -->)`);
  if (!pattern.test(text)) throw new Error(`README.md lost its ${name} marks`);
  return text.replace(pattern, (_, open, close) => open + value + close);
};
const readme = resolve(root, 'README.md');
let text = readFileSync(readme, 'utf8');
text = between(text, 'count', String(metas.length));
text = between(text, 'demos', `\n${table}\n`);

const outputs = { 'docs/DEMOS.md': demos, 'docs/CREDITS.md': credits, 'README.md': text };
const old = Object.entries(outputs).filter(([name, content]) => {
  const file = resolve(root, name);
  return !existsSync(file) || readFileSync(file, 'utf8') !== content;
});

/** The questions we want to answer have to point to pages that exist. */
const queries = readFileSync(resolve(root, 'docs/aeo/QUERIES.md'), 'utf8');
const search = JSON.parse(readFileSync(resolve(site, 'src/data/search.json'), 'utf8'));
const paths = [...queries.matchAll(/`(\/[^`]*)`/g)].map(([, path]) => path.replace(/#.*/, ''));
const wrong = paths.filter((path) => !search[path]);
if (wrong.length > 0 || paths.length < 20) {
  console.error(`QUERIES.md has ${paths.length} answers. Without a page: ${wrong.join(', ')}`);
  process.exit(1);
}

if (check) {
  if (old.length > 0) {
    console.error(
      `Old: ${old.map(([name]) => name).join(', ')}. Run node scripts/generate-docs.mjs`,
    );
    process.exit(1);
  }
  console.log(`ok the docs of ${brand.name} agree with the ${metas.length} demos`);
} else {
  for (const [name, content] of old) {
    mkdirSync(dirname(resolve(root, name)), { recursive: true });
    writeFileSync(resolve(root, name), content);
  }
  console.log(`${old.length} files written`);
}
