/**
 * Builds the engines of the scenes inside the pinned container.
 *
 *   node scripts/build-scenes.mjs           build and write
 *   node scripts/build-scenes.mjs --check   rebuild and compare with the committed files
 */
import { execFileSync } from 'node:child_process';
import { globSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const site = resolve(import.meta.dirname, '..');
const lab = resolve(site, '..');
const check = process.argv.includes('--check');
execFileSync(
  resolve(lab, 'toolchain/run'),
  ['cargo', 'build', '-q', '--release', '--offline', '--target-dir', '/cache/scenes'],
  { env: { ...process.env, LAB_DIR: 'scenes' }, stdio: 'inherit' },
);
let old = 0;
for (const file of globSync('scenes/*/src/lib.rs', { cwd: lab }).sort()) {
  const name = file.split('/')[1];
  if (name === 'common') continue;
  const made = readFileSync(
    resolve(lab, `.cache/scenes/wasm32-unknown-unknown/release/scene_${name}.wasm`),
  );
  const target = resolve(site, `public/scenes/${name}.wasm`);
  if (check) {
    const same = made.equals(readFileSync(target));
    if (!same) old += 1;
    console.log(`${same ? 'ok ' : 'OLD'} ${name}`);
  } else {
    writeFileSync(target, made);
    console.log(`${name}: ${made.length} bytes`);
  }
}
if (old > 0) process.exit(1);
