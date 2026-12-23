import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { checkVectors, same } from '../../../kit/scripts/vectors.mjs';
import { describe as info, select } from '../../../scripts/build-demos.mjs';
import { codes, surprise } from '../../../scripts/record.mjs';
import { verifyWing } from '../../../scripts/verify-wing.mjs';

const probe = readFileSync(new URL('../../fixtures/bridge/rust-probe.wasm', import.meta.url));
const vectors = {
  cases: [
    { name: 'echo', input: 'hi', output: 'echo: hi' },
    { name: 'stops', input: 'panic', crash: true },
  ],
};

let lab: string;
const put = (path: string, data: string | Uint8Array) => {
  mkdirSync(dirname(join(lab, path)), { recursive: true });
  writeFileSync(join(lab, path), data);
};

beforeEach(() => {
  lab = mkdtempSync(join(tmpdir(), 'wing-'));
  put('site/src/generated/wasm.json', JSON.stringify({ one: info(probe, 'rustc 1.0.0') }));
});
afterEach(() => rmSync(lab, { recursive: true }));

function completeDemo() {
  const meta = { slug: 'one', wing: 'w', order: 1, title: 'T', idea: 'I', kind: 'live' };
  put(
    'site/src/demos/w/one/meta.ts',
    `export const meta = ${JSON.stringify({ ...meta, challenge: 'C' })}`,
  );
  put('site/src/demos/w/one/Demo.svelte', '<p>one</p>');
  put('site/docs/demos/w/one.md', '# One');
  put('site/public/wasm/w/one.wasm', probe);
  put('demos/w/one/src/lib.rs', '#[test]\nfn works() {}');
  put('demos/w/one/vectors.json', JSON.stringify(vectors));
}

test('an empty wing is never complete', async () => {
  expect((await verifyWing(lab, 'w', 8)).problems).toEqual(['w has 0 demos, not 8']);
});

test('a complete demo passes, and each missing part is named', async () => {
  completeDemo();
  expect((await verifyWing(lab, 'w', 1)).problems).toEqual([]);
  rmSync(join(lab, 'demos/w/one/vectors.json'));
  put('site/docs/demos/w/one.md', '# One\nTODO');
  expect((await verifyWing(lab, 'w', 1)).problems).toEqual([
    'one: unfinished one.md',
    'one: has no vectors.json',
  ]);
});

test('a module that changed without its manifest is caught', async () => {
  completeDemo();
  put('site/src/generated/wasm.json', '{}');
  expect((await verifyWing(lab, 'w', 1)).problems).toEqual([
    'one: the module is not the one in wasm.json',
  ]);
});

test('vectors report wrong answers and empty files', () => {
  expect(checkVectors(probe, vectors)).toEqual([]);
  expect(checkVectors(probe, { cases: [{ name: 'x', input: 'a', output: 'b' }] })).toEqual([
    'x: got echo: a',
  ]);
  expect(checkVectors(probe, { cases: [] })).toEqual(['vectors.json has no cases']);
});

test('a tolerance applies to numbers, not to words', () => {
  expect(same('x = 1.001', 'x = 1.002', 0.01)).toBe(true);
  expect(same('x = 1.1', 'x = 1.2', 0.01)).toBe(false);
  expect(same('y = 1.001', 'x = 1.002', 0.01)).toBe(false);
});

test('a name that matches no demo is an error', () => {
  expect(() => select([{ wing: 'w', slug: 'one', out: '' }], ['two'])).toThrow('No demo: two');
});

test('a recording stops when the compiler does not do what was promised', () => {
  const refused = { id: 'move', expect: 'refused', code: 'E0382' };
  expect(codes('error[E0382]: borrow of moved value')).toEqual(['E0382']);
  expect(surprise(refused, { exit: 101, output: 'error[E0382]' })).toBeUndefined();
  expect(surprise(refused, { exit: 0, output: '' })).toBe('move: exit 0');
  expect(surprise(refused, { exit: 101, output: 'error[E0499]' })).toBe('move: no E0382');
});
