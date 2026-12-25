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
    .map(([wing, slug]) => ({
      wing,
      slug,
      cargo: readFileSync(resolve(root, 'demos', wing, slug, 'Cargo.toml'), 'utf8'),
    }))
    .filter(({ cargo }) => cargo.includes('cdylib'))
    .map(({ wing, slug, cargo }) => ({
      wing,
      slug,
      out: `public/wasm/${wing}/${slug}.wasm`,
      // Some have their own workspace, because of the versions they need.
      alone: /^\[workspace\]/m.test(cargo),
    }));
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

/** Demos that compare with C keep it next to the Rust, in one file. */
function buildC({ wing, slug }) {
  const folder = `demos/${wing}/${slug}`;
  const [source] = globSync('*.c', { cwd: resolve(lab, folder) });
  if (!source) return undefined;
  const flags = '--target=wasm32 -O2 -nostdlib -fno-builtin -Wall -Wextra -Werror';
  const command = `clang ${flags} -Wl,--no-entry -Wl,--strip-all ${source} -o /tmp/c.wasm && base64 /tmp/c.wasm`;
  const text = execFileSync(resolve(lab, 'toolchain/run'), ['bash', '-c', command], {
    env: { ...process.env, LAB_DIR: folder, LAB_EXTRA: '1' },
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  return {
    bytes: Buffer.from(text, 'base64'),
    out: `public/wasm/${wing}/${slug}-c.wasm`,
    toolchain: 'clang 19.1.7',
  };
}

function inContainer(folder, ...command) {
  return execFileSync(resolve(lab, 'toolchain/run'), command, {
    env: { ...process.env, LAB_DIR: folder },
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
  const toolchain = inContainer('demos', 'rustc', '--version')
    .trim()
    .split(' ')
    .slice(0, 2)
    .join(' ');
  const build = ['cargo', 'build', '-q', '--locked', '--release', '--target', TARGET];
  // One by one: built together, Cargo gives a shared library the features that any demo asks for,
  // and the bytes of a demo would depend on its neighbors.
  const shared = demos.filter((d) => !d.alone).map((d) => d.slug);
  const each = `for demo in "$@"; do ${build.join(' ')} -p "$demo" || exit 1; done`;
  if (shared.length > 0) inContainer('demos', 'bash', '-c', each, 'build', ...shared);
  for (const { wing, slug } of demos.filter((d) => d.alone)) {
    inContainer(`demos/${wing}/${slug}`, ...build);
  }

  const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
  let old = 0;
  const modules = demos.flatMap(({ wing, slug, out }) => {
    const file = `${slug.replaceAll('-', '_')}.wasm`;
    const bytes = readFileSync(resolve(lab, '.cache/target', TARGET, 'release', file));
    const c = buildC({ wing, slug });
    const rust = { wing, slug, out, bytes, toolchain };
    return c ? [rust, { wing, slug: `${slug}-c`, ...c }] : [rust];
  });
  for (const { wing, slug, out, bytes, toolchain } of modules) {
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
