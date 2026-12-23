/**
 * Records what the real tools say, for demos that cannot run in a browser.
 *
 *   node scripts/record.mjs <wing>/<slug>          run the steps and write the recording
 *   node scripts/record.mjs --check <wing>/<slug>  run again and compare the outcome
 *
 * The steps live in demos/<wing>/<slug>/record.json. Each one says whether it
 * should work or be refused; a surprise stops the recording.
 */
import { spawn } from 'node:child_process';
import { once } from 'node:events';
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

async function run(folder, step, extra = false) {
  const child = spawn(resolve(lab, 'toolchain/run'), ['bash', '-c', step.command], {
    env: { ...process.env, LAB_DIR: folder, LAB_EXTRA: extra ? '1' : '0' },
  });
  const chunks = [];
  child.stdout.on('data', (data) => chunks.push(data));
  child.stderr.on('data', (data) => chunks.push(data));
  const [exit] = await once(child, 'close');
  return { exit, output: Buffer.concat(chunks).toString().trimEnd() };
}

async function recordDemo(name, check) {
  const folder = `demos/${name}`;
  const { steps, extra, alone } = JSON.parse(
    readFileSync(resolve(lab, folder, 'record.json'), 'utf8'),
  );
  const play = async (step) => {
    const result = await run(folder, step, extra);
    const problem = surprise(step, result);
    if (problem) throw new Error(`${name}: ${problem}\n${result.output}`);
    console.log(`ok ${name} ${step.id}: ${step.expect}`);
    const source = step.file && readFileSync(resolve(lab, folder, step.file), 'utf8');
    return { ...step, source, ...result };
  };
  // Every step has its own container, so they can run together. A step that
  // measures time needs the computer for itself.
  const results = [];
  if (alone) for (const step of steps) results.push(await play(step));
  else results.push(...(await Promise.all(steps.map(play))));
  if (check) return;
  const toolchain = (await run('demos', { command: 'rustc --version' })).output;
  const target = resolve(site, 'recordings', `${name}.json`);
  mkdirSync(dirname(target), { recursive: true });
  const date = new Date().toISOString().slice(0, 10);
  writeFileSync(target, `${JSON.stringify({ toolchain, date, steps: results }, null, 2)}\n`);
}

async function main(args) {
  const names = args.filter((arg) => !arg.startsWith('--'));
  if (names.length === 0) throw new Error('Say which demo: <wing>/<slug>');
  for (const name of names) await recordDemo(name, args.includes('--check'));
}

if (process.argv[1] === import.meta.filename) await main(process.argv.slice(2));
