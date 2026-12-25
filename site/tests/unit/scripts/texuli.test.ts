import { expect, test } from 'vitest';
import { inspect } from '../../../kit/scripts/check-texuli.mjs';

test('accepts Texuli components and tokens', () => {
  const good = `<script>import { Button } from 'texuli/button';</script>
<Button>Go</Button>
<style>p { color: var(--tx-link); }</style>`;
  expect(inspect('good.svelte', good)).toEqual([]);
});

test('names the line and the reason', () => {
  expect(inspect('bad.svelte', '<p>hi</p>\n<input />')).toEqual([
    'bad.svelte:2: has a hand-made <input>; use the Texuli component',
  ]);
});

test('catches a token that nobody defines', () => {
  const css = 'p { color: var(--tx-link); background: var(--tx-nope); }';
  expect(inspect('a.css', css, new Set(['--tx-link']))).toEqual([
    'a.css:1: uses --tx-nope, which does not exist',
  ]);
});
