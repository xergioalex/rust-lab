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
