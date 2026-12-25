<script lang="ts">
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { Textarea } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const formats = [
  { id: 'runs', name: 'Count repetitions', about: 'ten lines, by hand' },
  { id: 'lz4', name: 'LZ4', about: 'in a hurry' },
  { id: 'deflate', name: 'Deflate', about: 'the one in ZIP and PNG' },
  { id: 'zstd', name: 'Zstandard', about: 'its fastest level' },
  { id: 'brotli', name: 'Brotli', about: 'made for the web' },
].map((format) => ({ ...format, program: new Program(() => wasm) }));
const prose = `The compiler reads the program before anyone runs it. If the program lends a value and then tries to change it, the compiler stops and explains the problem. At first this is annoying. After some weeks the programmer starts to think like the compiler, and after some months the programmer misses the compiler when working with another language.`;
let seed = 1;
const random = (count: number, letters: string) => {
  let text = '';
  for (let i = 0; i < count; i++) {
    seed = (seed * 48271) % 2147483647;
    text += letters[seed % letters.length];
  }
  return text;
};
const samples = {
  Prose: () => prose,
  JSON: () =>
    JSON.stringify(
      Array.from({ length: 40 }, (_, i) => ({
        id: i,
        name: `user${i}`,
        active: i % 3 === 0,
        score: (i * 37) % 100,
      })),
      null,
      1,
    ),
  'Only one letter': () => 'z'.repeat(2000),
  DNA: () => random(2000, 'ACGT'),
  Noise: () => random(2000, 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789+/'),
};
let text = $state(prose);
$effect(() => {
  for (const { id, program } of formats) program.run(`${id}\n${text}`);
});
$effect(() => () => {
  for (const { program } of formats) program.close();
});
interface Score {
  before: number;
  after: number;
  returned: boolean;
}
const scores = $derived(
  formats.map(({ program, ...format }) => {
    const score = program.text ? (JSON.parse(program.text) as Score) : undefined;
    return { ...format, score, ms: program.ms ?? 0, crash: program.crash };
  }),
);
const phase = $derived(
  scores.some((s) => s.crash) ? 'crash' : scores.every((s) => s.score) ? 'done' : 'waiting',
);
const widest = $derived(
  Math.max(1, ...scores.map((s) => Math.max(s.score?.after ?? 0, s.score?.before ?? 0))),
);
const best = $derived(Math.min(...scores.map((s) => s.score?.after ?? Number.POSITIVE_INFINITY)));
const before = $derived(scores[0]?.score?.before ?? 0);
</script>

<div class="page">
  <div class="row">{#each Object.entries(samples) as [name, make] (name)}<Button size="sm" variant="secondary" onclick={() => { text = make(); }}>{name}</Button>{/each}</div>
  <Field label="Your text">{#snippet children(control)}<Textarea {...control.props} bind:value={text} rows={6} spellcheck={false} />{/snippet}</Field>
  <div class="arena" data-state={phase} aria-live="polite">
    <Text>Original: <strong>{before.toLocaleString('en')} bytes</strong>. The thin mark shows it.</Text>
    {#each scores as { id, name, about, score, ms } (id)}
      <div class="lane">
        <span class="name"><strong>{name}</strong> <small>{about}</small></span>
        <span class="track">
          <span class={['bar', { best: score?.after === best }]} style:inline-size={`${((score?.after ?? 0) / widest) * 100}%`}></span>
          <i style:inset-inline-start={`${(before / widest) * 100}%`}></i>
        </span>
        <span class="size">{(score?.after ?? 0).toLocaleString('en')} bytes{score?.after === best ? ', the smallest' : ''}</span>
        <small class="size">{ms.toFixed(1)} ms there and back{score && !score.returned ? ', and it came back broken' : ''}</small>
      </div>
    {/each}
  </div>
</div>

<style>
  .page, .arena { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .arena { gap: 0.9rem; }
  .row { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  .lane { display: grid; grid-template-columns: 1fr auto; gap: 0.15rem 1rem; font-size: 0.9375rem; font-variant-numeric: tabular-nums; }
  .track { grid-column: 1 / -1; grid-row: 2; position: relative; block-size: 0.9rem; border-inline-start: 1px solid var(--tx-muted-foreground); }
  .bar { position: absolute; inset-block: 0; border-radius: 0 4px 4px 0; background: var(--tx-muted-foreground); transition: inline-size 0.25s; }
  .bar.best { background: var(--tx-primary); }
  i { position: absolute; inset-block: -0.2rem; border-inline-start: 2px solid var(--tx-foreground); translate: -2px; }
  small { color: var(--tx-muted-foreground); }
  small.size { grid-column: 1 / -1; }
  @media (prefers-reduced-motion: reduce) { .bar { transition: none; } }
</style>
