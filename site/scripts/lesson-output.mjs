/**
 * Runs the lessons and keeps what they print: node scripts/lesson-output.mjs
 * With --check it only looks for lessons that changed after they were recorded.
 */
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const root = resolve(import.meta.dirname, '../..');
const file = resolve(import.meta.dirname, '../src/generated/lessons.json');
const lessons = readdirSync(resolve(root, 'src'))
  .filter((name) => /^\d\d_/.test(name))
  .sort();
const print = (name) =>
  createHash('sha256')
    .update(readFileSync(resolve(root, 'src', name, 'src/main.rs')))
    .digest('hex');

if (process.argv.includes('--check')) {
  const recorded = JSON.parse(readFileSync(file, 'utf8'));
  const old = lessons.filter((name) => recorded[name]?.sha256 !== print(name));
  if (old.length > 0) {
    console.error(`Changed since the last recording: ${old.join(', ')}`);
    process.exit(1);
  }
  console.log(`ok ${lessons.length} lessons and their output agree`);
} else {
  const recorded = {};
  for (const name of lessons) {
    const options = { cwd: root, encoding: 'utf8', timeout: 60_000 };
    const output = execFileSync('cargo', ['run', '-q', '--bin', name], options);
    recorded[name] = { sha256: print(name), output: output.trimEnd() };
  }
  writeFileSync(file, `${JSON.stringify(recorded, null, 2)}\n`);
  console.log(`${lessons.length} lessons recorded`);
}
