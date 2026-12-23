/**
 * Builds demos to WebAssembly inside the pinned container.
 *
 *   node scripts/build-demos.mjs [name...]          build and write
 *   node scripts/build-demos.mjs --check [name...]  rebuild and compare with the committed files
 *
 * A name is a wing, a demo, or `labkit` (the modules that test the bridge).
 */
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { globSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, resolve } from 'node:path';
import { gzipSync } from 'node:zlib';

const site = resolve(import.meta.dirname, '..');
const lab = resolve(site, '..');
const manifestPath = resolve(site, 'src/generated/wasm.json');
const TARGET = 'wasm32-unknown-unknown';

/** Size and digest of a module, as the page shows them. */
export function describe(bytes, toolchain) {
  return {
    bytes: bytes.length,
    gzip: gzipSync(bytes, { level: 9 }).length,
    sha256: createHash('sha256').update(bytes).digest('hex'),
    toolchain,
  };
}

export function findDemos(root = lab) {
  const live = globSync('demos/*/*/Cargo.toml', { cwd: root })
    .map((file) => dirname(file).split('/').slice(1))
    .filter(([wing, slug]) =>
      readFileSync(resolve(root, 'demos', wing, slug, 'Cargo.toml'), 'utf8').includes('cdylib'),
    )
    .map(([wing, slug]) => ({ wing, slug, out: `public/wasm/${wing}/${slug}.wasm` }));
  const probes = ['probe', 'probe-world'].map((slug) => ({
    wing: 'labkit',
    slug,
    out: `tests/fixtures/bridge/rust-${slug}.wasm`,
  }));
  return [...probes, ...live].sort((a, b) => a.out.localeCompare(b.out));
}

/** An unknown name is an error: a check that checks nothing must not pass. */
export function select(demos, names) {
  for (const name of names) {
    if (!demos.some((d) => d.wing === name || d.slug === name)) throw new Error(`No demo: ${name}`);
  }
  return names.length === 0
    ? demos
    : demos.filter((d) => names.includes(d.wing) || names.includes(d.slug));
}

function inContainer(...command) {
  return execFileSync(resolve(lab, 'toolchain/run'), command, {
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
  });
}

function main(args) {
  const check = args.includes('--check');
  const demos = select(
    findDemos(),
    args.filter((arg) => !arg.startsWith('--')),
  );
  const toolchain = inContainer('rustc', '--version').trim().split(' ').slice(0, 2).join(' ');
  const packages = demos.flatMap((d) => ['-p', d.slug]);
  inContainer('cargo', 'build', '-q', '--locked', '--release', '--target', TARGET, ...packages);

  const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
  let old = 0;
  for (const { wing, slug, out } of demos) {
    const file = `${slug.replaceAll('-', '_')}.wasm`;
    const bytes = readFileSync(resolve(lab, '.cache/target', TARGET, 'release', file));
    const imports = WebAssembly.Module.imports(new WebAssembly.Module(bytes));
    if (imports.length > 0) throw new Error(`${slug} asks the browser for ${imports[0].name}`);
    const info = describe(bytes, toolchain);
    const target = resolve(site, out);
    if (check) {
      const committed = describe(readFileSync(target), toolchain);
      const listed = manifest[slug];
      const same = committed.sha256 === info.sha256 && listed?.sha256 === info.sha256;
      if (!same) old += 1;
      console.log(`${same ? 'ok ' : 'OLD'} ${basename(out)} ${info.bytes} bytes`);
    } else {
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(target, bytes);
      manifest[slug] = info;
      console.log(`${wing}/${slug}: ${info.bytes} bytes, ${info.gzip} compressed`);
    }
  }
  if (!check) {
    const sorted = Object.fromEntries(
      Object.entries(manifest).sort(([a], [b]) => a.localeCompare(b)),
    );
    writeFileSync(manifestPath, `${JSON.stringify(sorted, null, 2)}\n`);
  }
  if (old > 0) process.exit(1);
}

if (process.argv[1] === import.meta.filename) main(process.argv.slice(2));
