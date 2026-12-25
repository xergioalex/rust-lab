<script lang="ts">
import { Button } from 'texuli/button';
import { Text } from 'texuli/typography';
import type { Program } from './program.svelte.ts';

interface Props {
  lanes: { name: string; program: Program; input: string }[];
  rounds?: number;
}
let { lanes, rounds = 7 }: Props = $props();

interface Result {
  name: string;
  median: number;
  min: number;
  max: number;
}
let results = $state.raw<Result[]>([]);
let racing = $state(false);
let problem = $state('');
const widest = $derived(Math.max(...results.map((r) => r.median), 0.001));
const question = $derived(lanes.map((lane) => lane.input).join('|'));

$effect(() => {
  void question;
  results = [];
});

/** The lanes take turns, so a busy moment of the computer does not hurt only one. */
async function race() {
  racing = true;
  problem = '';
  const entries = lanes.map((lane) => ({ ...lane, times: [] as number[] }));
  const asked = question;
  try {
    for (let i = 0; i < rounds; i++) {
      for (const lane of entries) lane.times.push(await lane.program.measure(lane.input));
    }
    if (asked === question) {
      results = entries.map(({ name, times }) => {
        const sorted = times.toSorted((a, b) => a - b);
        return {
          name,
          median: sorted[Math.floor(sorted.length / 2)] ?? 0,
          min: sorted[0] ?? 0,
          max: sorted.at(-1) ?? 0,
        };
      });
    }
  } catch {
    problem = 'The race stopped before the end. Try a smaller size.';
  } finally {
    racing = false;
  }
}
</script>

<div class="race">
  <div><Button onclick={race} loading={racing} loadingLabel="Racing">Race them, {rounds} rounds</Button></div>
  <div class="results" role="status">
    {#if problem}<Text>{problem}</Text>{/if}
    {#each results as { name, median, min, max } (name)}
      <Text size="sm">{name}: <strong>{median.toFixed(1)} ms</strong> (from {min.toFixed(1)} to {max.toFixed(1)})</Text>
      <div class="bar" style:inline-size={`${(median / widest) * 100}%`}></div>
    {/each}
  </div>
</div>

<style>
  .race { display: grid; gap: 1rem; }
  .results { display: grid; gap: 0.35rem; min-block-size: 6rem; align-content: start; }
  .bar { block-size: 0.75rem; background: var(--tx-primary); border-radius: var(--tx-shape-radius-sm); }
</style>
