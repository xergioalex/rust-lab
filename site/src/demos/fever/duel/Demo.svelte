<script lang="ts">
import { type LabModule, load } from '@kit/bridge/index.ts';
import Choices from '@kit/stage/Choices.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import { Alert } from 'texuli/alert';
import { Button } from 'texuli/button';
import { Text } from 'texuli/typography';
import { rivals } from './rivals.ts';

let { wasm }: DemoProps = $props();
const ROUNDS = 9;
/** `times` repeats a small job until it can be measured. */
const jobs = [
  {
    value: 'planets',
    label: 'Planets',
    input: '150000',
    times: 1,
    idea: 'Five planets pull on each other 150,000 times. Pure arithmetic.',
  },
  {
    value: 'primes',
    label: 'Primes',
    input: '4000000',
    times: 1,
    idea: 'All the primes below four million, by crossing out multiples.',
  },
  {
    value: 'sort',
    label: 'Sorting',
    input: '400000',
    times: 1,
    idea: 'Sort 400,000 numbers. JavaScript uses its own sort, which is not written in JavaScript.',
  },
  {
    value: 'capitals',
    label: 'Small talk',
    input: 'an arepa, please',
    times: 20000,
    idea: 'Put a short sentence in capitals, 20,000 times. The text has to travel to Rust and come back each time.',
  },
];
let chosen = $state('planets');
const job = $derived(jobs.find((each) => each.value === chosen) ?? jobs[0]);
let lab = $state.raw<LabModule>();
let problem = $state('');
let racing = $state(false);
interface Lane {
  name: string;
  median: number;
  low: number;
  high: number;
}
let results = $state.raw<Lane[]>([]);
let same = $state(true);
let bet = $state('');
$effect(() => {
  load(wasm).then(
    (module) => {
      lab = module;
    },
    () => {
      problem = 'The module did not load. Check your connection and start over.';
    },
  );
});
$effect(() => {
  void chosen;
  results = [];
  bet = '';
});

const breathe = () =>
  new Promise((resolve) => {
    setTimeout(resolve, 0);
  });
async function race(name: string) {
  const [rust, current] = [lab, job];
  const script = current && rivals[current.value];
  if (racing || !rust || !current || !script) return;
  bet = name;
  results = [];
  racing = true;
  const lanes = [
    {
      name: 'Rust',
      work: () => rust.text(`${current.value} ${current.input}`),
      times: [] as number[],
      answer: '',
    },
    { name: 'JavaScript', work: () => script(current.input), times: [] as number[], answer: '' },
  ];
  // They take turns. The first round is to warm up and does not count.
  for (let round = 0; round <= ROUNDS; round++) {
    for (const lane of round % 2 ? lanes : lanes.toReversed()) {
      await breathe();
      const start = performance.now();
      for (let i = 0; i < current.times; i++) lane.answer = lane.work();
      if (round > 0) lane.times.push(performance.now() - start);
    }
  }
  racing = false;
  if (current.value !== chosen) return;
  same = lanes[0]?.answer === lanes[1]?.answer;
  results = lanes.map(({ name, times }) => {
    const sorted = times.toSorted((a, b) => a - b);
    return {
      name,
      median: sorted[ROUNDS >> 1] ?? 0,
      low: sorted[0] ?? 0,
      high: sorted.at(-1) ?? 0,
    };
  });
}
const verdict = $derived.by(() => {
  const [fast, slow] = results.toSorted((a, b) => a.median - b.median);
  if (!fast || !slow) return '';
  if (!same) return 'The answers are different, so this round does not count.';
  const times = slow.median / Math.max(fast.median, 0.01);
  const paid = bet === fast.name ? 'You win your bet.' : 'You lose your bet.';
  return times < 1.15
    ? 'Both gave the same answer. It is a tie: the difference is smaller than the noise, so keep your money.'
    : `Both gave the same answer. ${fast.name} wins, ${times.toFixed(1)} times faster. ${paid}`;
});
const slowest = $derived(Math.max(...results.map((lane) => lane.median), 0.01));
</script>

<div class="page" data-state={problem ? 'crash' : lab ? 'done' : 'waiting'}>
  {#if problem}<Alert tone="error" title="Rust did not arrive">{problem}</Alert>{/if}
  <Choices label="Round" bind:value={chosen} options={jobs} />
  <Text>{job?.idea}</Text>
  <div class="bets">
    <Text as="span" weight="medium">Who wins? {ROUNDS} rounds.</Text>
    {#each ['Rust', 'JavaScript'] as name (name)}
      <Button disabled={!lab} onclick={() => race(name)} loading={racing && bet === name} loadingLabel="Racing">I bet on {name}</Button>
    {/each}
  </div>
  <div class="lanes" role="status">
    {#each results as { name, median, low, high } (name)}
      <div>
        <Text size="sm" tabular><strong>{name}</strong>: {median.toFixed(1)} ms (from {low.toFixed(1)} to {high.toFixed(1)})</Text>
        <div class="bar" style:inline-size={`${(median / slowest) * 100}%`}></div>
      </div>
    {/each}
    {#if verdict}<Text weight="medium">{verdict}</Text>{/if}
  </div>
</div>

<style>
  .page, .lanes { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .bets { display: flex; flex-wrap: wrap; align-items: center; gap: 0.75rem; }
  .lanes { gap: 0.75rem; min-block-size: 9rem; align-content: start; }
  .bar { block-size: 1rem; min-inline-size: 2px; margin-block-start: 0.25rem; background: var(--tx-primary); border-radius: 0 var(--tx-shape-radius-sm) var(--tx-shape-radius-sm) 0; }
</style>
