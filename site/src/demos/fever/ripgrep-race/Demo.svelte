<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import { Text } from 'texuli/typography';

let { recording }: DemoProps = $props();
const notes: Record<string, string> = {
  word: 'This is how people use both. ripgrep spreads the files among all the threads of the processor, and grep uses one. That is most of the difference, and it is a decision of design more than of language.',
  fair: 'Now ripgrep has a single thread and cannot skip any file. The beating becomes a small advantage. This is the case that the headlines do not tell.',
  pattern:
    'Any eight letters followed by “Error”, in any alphabet. Here a lot depends on how each one turns the pattern into a machine that reads bytes, and ripgrep also has its eight threads back.',
  'one-file':
    'One thread each, and a file that is three copies of the standard library stuck together. Nobody can win by opening files at the same time.',
  small:
    'One file that fits on a few screens. grep takes half the time, because ripgrep prepares itself for a large job that never comes. Our 30 lines prepare nothing. In a script that calls it thousands of times, this counts.',
};
const cases = $derived((recording?.steps ?? []).filter((step) => step.id !== 'versions'));
const options = $derived(cases.map((step) => ({ value: step.id, label: step.title })));
let chosen = $state('word');
const lines = $derived((cases.find((step) => step.id === chosen)?.output ?? '').split('\n'));
const lanes = $derived(
  lines.slice(1).flatMap((line) => {
    const [, name, ms, low, high, found] =
      /^(\S+) ([\d.]+) ms, from ([\d.]+) to ([\d.]+), (\d+)/.exec(line) ?? [];
    return name
      ? [
          {
            name: name === 'mini' ? 'Our 30 lines' : name,
            ms: Number(ms),
            low,
            high,
            found: Number(found),
          },
        ]
      : [];
  }),
);
const slowest = $derived(Math.max(...lanes.map((lane) => lane.ms), 0.1));
const tools = $derived(
  (recording?.steps.find((step) => step.id === 'versions')?.output ?? '').split('\n'),
);
</script>

<div class="page" data-state={lanes.length > 0 ? 'done' : 'waiting'}>
  <Choices label="Case" bind:value={chosen} {options} />
  <div class="lanes" aria-live="polite">
    <Text size="sm" tone="muted">{lines[0]?.replace('searched', 'Searching')}</Text>
    {#each lanes as { name, ms, low, high, found } (name)}
      <div>
        <Text size="sm" tabular><strong>{name}</strong>: {ms} ms <span class="more">(from {low} to {high}, {found.toLocaleString('en')} lines)</span></Text>
        <div class="bar" style:inline-size={`${(ms / slowest) * 100}%`}></div>
      </div>
    {/each}
  </div>
  <Text>{notes[chosen]}</Text>
  <Text size="sm" tone="muted">Measured on {recording?.date} with {tools.slice(0, 3).join(', ')}, on an {tools[4]} with {tools[5]}. Median of 12 runs, with the files already in memory.</Text>
</div>

<style>
  .page, .lanes { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .lanes { gap: 0.75rem; min-block-size: 11rem; align-content: start; }
  .bar { block-size: 1rem; min-inline-size: 2px; margin-block-start: 0.25rem; background: var(--tx-primary); border-radius: 0 var(--tx-shape-radius-sm) var(--tx-shape-radius-sm) 0; }
  .more { color: var(--tx-muted-foreground); }
</style>
