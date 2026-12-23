/**
 * Says whether a wing is complete: node scripts/verify-wing.mjs <wing> <count>
 *
 * Every demo needs its page, its explanation, tested Rust, and either a module
 * that passes the shared vectors or a recording of the real tools.
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, globSync, readFileSync } from 'node:fs';
import { basename, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { checkVectors } from '../kit/scripts/vectors.mjs';

const PLACEHOLDER = /\b(TODO|TBD|FIXME|lorem ipsum)\b/i;

export async function verifyWing(lab, wing, count) {
  const problems = [];
  const site = resolve(lab, 'site');
  const slugs = globSync(`src/demos/${wing}/*/`, { cwd: site }).map((path) => basename(path));
  if (slugs.length !== count) problems.push(`${wing} has ${slugs.length} demos, not ${count}`);
  if (slugs.length === 0) return { slugs, problems };

  const manifest = JSON.parse(readFileSync(resolve(site, 'src/generated/wasm.json'), 'utf8'));
  const orders = new Set();
  for (const slug of slugs) {
    const report = (text) => problems.push(`${slug}: ${text}`);
    const page = resolve(site, 'src/demos', wing, slug);
    const crate = resolve(lab, 'demos', wing, slug);
    const needed = [
      resolve(page, 'meta.ts'),
      resolve(page, 'Demo.svelte'),
      resolve(site, 'docs/demos', wing, `${slug}.md`),
    ];
    const missing = needed.filter((file) => !existsSync(file));
    for (const file of missing) report(`missing ${file.slice(lab.length + 1)}`);
    if (missing.length > 0) continue;
    for (const file of needed) {
      if (PLACEHOLDER.test(readFileSync(file, 'utf8'))) report(`unfinished ${basename(file)}`);
    }

    const { meta } = await import(pathToFileURL(needed[0]).href);
    if (meta.slug !== slug || meta.wing !== wing) report('meta.ts names another demo');
    if (orders.has(meta.order)) report(`order ${meta.order} is taken`);
    orders.add(meta.order);
    for (const field of ['title', 'idea', 'challenge']) {
      if (!meta[field]?.trim()) report(`meta.ts has no ${field}`);
    }

    const sources = globSync('**/*.rs', { cwd: crate, exclude: ['target/**'] });
    const rust = sources.map((file) => readFileSync(resolve(crate, file), 'utf8')).join('\n');
    if (!rust) report('has no Rust');

    if (meta.kind === 'live') {
      if (!rust.includes('#[test]')) report('has no Rust tests');
      const wasm = resolve(site, 'public/wasm', wing, `${slug}.wasm`);
      const vectors = resolve(crate, 'vectors.json');
      if (!existsSync(wasm)) report('has no module');
      else if (!existsSync(vectors)) report('has no vectors.json');
      else {
        const bytes = readFileSync(wasm);
        const digest = createHash('sha256').update(bytes).digest('hex');
        if (manifest[slug]?.sha256 !== digest) report('the module is not the one in wasm.json');
        const found = checkVectors(bytes, JSON.parse(readFileSync(vectors, 'utf8')));
        for (const problem of found) report(problem);
      }
    } else {
      const recording = resolve(site, 'recordings', wing, `${slug}.json`);
      if (!existsSync(recording)) report('has no recording');
      else if (!JSON.parse(readFileSync(recording, 'utf8')).steps?.length) {
        report('the recording is empty');
      }
    }
  }
  return { slugs, problems };
}

function cargo(cwd, packages) {
  return [
    ['fmt', ...packages, '--check'],
    ['clippy', '-q', ...packages, '--all-targets', '--', '-D', 'warnings'],
    ['test', '-q', ...packages],
  ].flatMap((command) => {
    const { status } = spawnSync('cargo', command, { cwd, stdio: ['ignore', 'ignore', 'inherit'] });
    return status === 0 ? [] : [`cargo ${command[0]} failed in ${basename(cwd)}`];
  });
}

async function main([wing, count]) {
  if (!wing || !Number(count)) throw new Error('Usage: verify-wing.mjs <wing> <count>');
  const lab = resolve(import.meta.dirname, '../..');
  const { slugs, problems } = await verifyWing(lab, wing, Number(count));
  if (problems.length === 0) {
    const crates = slugs
      .map((slug) => ({ slug, folder: resolve(lab, 'demos', wing, slug) }))
      .filter(({ folder }) => existsSync(resolve(folder, 'Cargo.toml')));
    // A crate with its own workspace gets the same checks, in its own folder.
    const alone = ({ folder }) =>
      /^\[workspace\]/m.test(readFileSync(resolve(folder, 'Cargo.toml'), 'utf8'));
    const shared = crates.filter((crate) => !alone(crate)).flatMap(({ slug }) => ['-p', slug]);
    if (shared.length > 0) problems.push(...cargo(resolve(lab, 'demos'), shared));
    for (const { folder } of crates.filter(alone)) problems.push(...cargo(folder, []));
  }
  for (const problem of problems) console.error(problem);
  if (problems.length > 0) process.exit(1);
  console.log(`ok ${wing}: ${slugs.length} complete demos`);
}

if (process.argv[1] === import.meta.filename) await main(process.argv.slice(2));
