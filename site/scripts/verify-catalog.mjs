/** Every wing with all its demos, and every module built again and compared byte for byte. */
import { spawnSync } from 'node:child_process';
import { wings } from '../src/wings.ts';

const COUNT = {
  hello: 8,
  ownership: 8,
  design: 5,
  proof: 4,
  time: 6,
  text: 6,
  data: 5,
  worlds: 5,
  spectacle: 5,
  fever: 8,
};
const run = (...args) => {
  const { status } = spawnSync('node', args, { stdio: 'inherit' });
  if (status !== 0) process.exit(status ?? 1);
};
for (const { slug } of wings) run('scripts/verify-wing.mjs', slug, String(COUNT[slug]));
run('scripts/build-demos.mjs', '--check');
console.log(`ok ${Object.values(COUNT).reduce((sum, each) => sum + each)} demos`);
