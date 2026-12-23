/**
 * Writes the licenses of the libraries that travel inside the modules:
 * node scripts/licenses.mjs. Texts that repeat appear once.
 */
import { execFileSync } from 'node:child_process';
import { globSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';

const site = resolve(import.meta.dirname, '..');
const demos = resolve(site, '../demos');
const TARGET = 'wasm32-unknown-unknown';

/** Libraries that end inside a module, and not those that only help to build it. */
function shipped(folder) {
  const command = ['metadata', '--format-version', '1', '--locked', '--filter-platform', TARGET];
  const output = execFileSync('cargo', command, { cwd: folder, maxBuffer: 2 ** 28 });
  const { packages, resolve: graph, workspace_members: members } = JSON.parse(output);
  const byId = new Map(packages.map((each) => [each.id, each]));
  const nodes = new Map(graph.nodes.map((node) => [node.id, node]));
  const seen = new Set();
  const pending = [...members];
  while (pending.length > 0) {
    const id = pending.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    const macro = byId.get(id).targets.some((target) => target.kind.includes('proc-macro'));
    if (macro) continue;
    for (const { pkg, dep_kinds: kinds } of nodes.get(id).deps) {
      if (kinds.some((kind) => kind.kind === null)) pending.push(pkg);
    }
  }
  return [...seen].map((id) => byId.get(id)).filter((each) => each.source);
}

const alone = globSync('*/*/Cargo.toml', { cwd: demos }).filter((file) => {
  const text = readFileSync(resolve(demos, file), 'utf8');
  return /^\[workspace\]/m.test(text) && text.includes('cdylib');
});
const crates = new Map();
for (const folder of [demos, ...alone.map((file) => resolve(demos, dirname(file)))]) {
  for (const crate of shipped(folder)) crates.set(`${crate.name} ${crate.version}`, crate);
}

const texts = new Map();
const lines = [];
for (const name of [...crates.keys()].sort()) {
  const { license, repository, manifest_path: manifest } = crates.get(name);
  const folder = dirname(manifest);
  const files = globSync('{LICENSE,LICENCE,COPYING,NOTICE,license}*', { cwd: folder }).sort();
  const numbers = files.flatMap((file) => {
    try {
      const text = readFileSync(resolve(folder, file), 'utf8').trim();
      if (!texts.has(text)) texts.set(text, texts.size + 1);
      return [texts.get(text)];
    } catch {
      return [];
    }
  });
  const where = numbers.length > 0 ? `text ${numbers.join(', ')}` : 'text in its repository';
  lines.push(`${name} | ${license ?? 'see its repository'} | ${repository ?? ''} | ${where}`);
}
for (const name of ['inter', 'jetbrains-mono']) {
  const text = readFileSync(
    resolve(site, `node_modules/@fontsource-variable/${name}/LICENSE`),
    'utf8',
  ).trim();
  texts.set(text, texts.size + 1);
  lines.push(
    `${name} (font) | OFL-1.1 | https://fontsource.org/fonts/${name} | text ${texts.size}`,
  );
}
const body = [...texts].map(([text, number]) => `${'='.repeat(72)}\nText ${number}\n\n${text}\n`);
const intro = `Libraries inside the WebAssembly modules of this laboratory.
Name and version | license | source code | license text below
None of them was modified. web-time is replaced by the file in
demos/fever/python-linter/no-clock.
`;
writeFileSync(
  resolve(site, 'public/licenses.txt'),
  `${intro}\n${lines.join('\n')}\n\n${body.join('\n')}`,
);
console.log(`${crates.size} libraries, ${texts.size} license texts`);
