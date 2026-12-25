/** Checks a module against vectors.json, the file both languages must pass. */
import { createHash } from 'node:crypto';
import { LabModule } from '../bridge/module.ts';

const NUMBER = /-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/gi;

/** Same text; with a tolerance, the numbers inside may differ by that much. */
export function same(got, expected, tolerance = 0) {
  if (got === expected) return true;
  if (tolerance === 0) return false;
  if (got.replace(NUMBER, '#') !== expected.replace(NUMBER, '#')) return false;
  const numbers = (text) => (text.match(NUMBER) ?? []).map(Number);
  const wanted = numbers(expected);
  return numbers(got).every((value, i) => Math.abs(value - wanted[i]) <= tolerance);
}

/**
 * @param {BufferSource} wasm
 * @param {{ cases: Record<string, any>[], tolerance?: number }} vectors
 * @returns {string[]} what went wrong
 */
export function checkVectors(wasm, { cases, tolerance }) {
  if (!cases?.length) return ['vectors.json has no cases'];
  const module = new LabModule(new WebAssembly.Module(wasm));
  const problems = [];
  for (const item of cases) {
    try {
      let bytes;
      if (item.config) {
        const world = module.simulate(item.config);
        for (let i = 0; i < item.steps; i++) world.step(item.input ?? []);
        bytes = world.draw();
        world.stop();
      } else {
        bytes = module.bytes(new TextEncoder().encode(item.input));
      }
      if (item.crash) problems.push(`${item.name}: should have crashed`);
      else if (item.sha256) {
        const digest = createHash('sha256').update(bytes).digest('hex');
        if (digest !== item.sha256) problems.push(`${item.name}: digest ${digest}`);
      } else {
        const got = new TextDecoder().decode(bytes);
        if (!same(got, item.output, tolerance)) problems.push(`${item.name}: got ${got}`);
      }
    } catch (crash) {
      if (!item.crash) problems.push(`${item.name}: ${crash.message}`);
    }
  }
  return problems;
}
