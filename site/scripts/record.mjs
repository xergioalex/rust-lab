/**
 * Records what the real tools say, for demos that cannot run in a browser.
 *
 *   node scripts/record.mjs <wing>/<slug>          run the steps and write the recording
 *   node scripts/record.mjs --check <wing>/<slug>  run again and compare the outcome
 *
 * The steps live in demos/<wing>/<slug>/record.json. Each one says whether it
 * should work or be refused; a surprise stops the recording.
 */
import { spawnSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';

const site = resolve(import.meta.dirname, '..');
const lab = resolve(site, '..');

/** Error codes such as E0382: the part of a refusal that does not change. */
export const codes = (text) => [...new Set(text.match(/\bE\d{4}\b/g) ?? [])].sort();

/** Returns why a step did not go as promised, or nothing. */
export function surprise(step, { exit, output }) {
  if (step.expect !== 'accepted' && step.expect !== 'refused') {
    return `${step.id}: "expect" must be "accepted" or "refused"`;
  }
  if ((exit === 0) !== (step.expect === 'accepted')) return `${step.id}: exit ${exit}`;
  if (step.code && !codes(output).includes(step.code)) return `${step.id}: no ${step.code}`;
  return undefined;
}

function run(folder, step) {
  const start = performance.now();
  const result = spawnSync(resolve(lab, 'toolchain/run'), ['bash', '-c', step.command], {
    encoding: 'utf8',
    env: { ...process.env, LAB_DIR: folder },
  });
  if (result.error) throw result.error;
  return {
    exit: result.status,
    output: `${result.stdout}${result.stderr}`.trimEnd(),
    ms: Math.round(performance.now() - start),
  };
}

function main(args) {
  const check = args.includes('--check');
  const names = args.filter((arg) => !arg.startsWith('--'));
  if (names.length === 0) throw new Error('Say which demo: <wing>/<slug>');
  for (const name of names) {
    const folder = `demos/${name}`;
    const { steps } = JSON.parse(readFileSync(resolve(lab, folder, 'record.json'), 'utf8'));
    const results = steps.map((step) => {
      const result = run(folder, step);
      const problem = surprise(step, result);
      if (problem) throw new Error(`${name}: ${problem}\n${result.output}`);
      console.log(`ok ${name} ${step.id}: ${step.expect}`);
      return { ...step, ...result };
    });
    if (check) continue;
    const toolchain = run('demos', { command: 'rustc --version' }).output;
    const target = resolve(site, 'recordings', `${name}.json`);
    mkdirSync(dirname(target), { recursive: true });
    const date = new Date().toISOString().slice(0, 10);
    writeFileSync(target, `${JSON.stringify({ toolchain, date, steps: results }, null, 2)}\n`);
  }
}

if (process.argv[1] === import.meta.filename) main(process.argv.slice(2));
