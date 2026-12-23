<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const chain = new Program(() => wasm);
const loop = new Program(() => wasm);
const ROUNDS = 7;
let millions = $state(10);
let step = $state(3);
let times = $state<{ chain: number; loop: number } | undefined>();
let racing = $state(false);
let limit = $derived(millions * 1_000_000);

$effect(() => {
  times = undefined;
  chain.run(`chain ${limit} ${step}`);
  loop.run(`loop ${limit} ${step}`);
});

const median = (values: number[]) =>
  values.toSorted((x, y) => x - y)[Math.floor(values.length / 2)] ?? 0;

/** Both take turns, so a busy moment of the computer does not hurt only one. */
async function race() {
  racing = true;
  const spent = { chain: [] as number[], loop: [] as number[] };
  const input = ` ${limit} ${step}`;
  try {
    for (let i = 0; i < ROUNDS; i++) {
      spent.chain.push(await chain.measure(`chain${input}`));
      spent.loop.push(await loop.measure(`loop${input}`));
    }
    times = { chain: median(spent.chain), loop: median(spent.loop) };
  } finally {
    racing = false;
  }
}
const widest = $derived(times ? Math.max(times.chain, times.loop) : 1);
$effect(() => () => {
  chain.close();
  loop.close();
});
</script>

<div class="race">
  <Text>Of the numbers from 1 to {limit.toLocaleString('en')}: keep the multiples of {step}, square them, add them up.</Text>
  <Dial label="Limit, in millions" bind:value={millions} min={1} max={50} />
  <Dial label="Multiples of" bind:value={step} min={1} max={12} />
  <div class="lanes">
    <section aria-labelledby="lane-chain"><Text id="lane-chain" weight="semibold">Chain of steps</Text><Outcome program={chain} mono /></section>
    <section aria-labelledby="lane-loop"><Text id="lane-loop" weight="semibold">Loop by hand</Text><Outcome program={loop} mono /></section>
  </div>
  <div><Button onclick={race} loading={racing} loadingLabel="Racing">Race them, {ROUNDS} rounds</Button></div>
  <div class="times" role="status">
    {#if times}
      {#each [['Chain', times.chain], ['Loop', times.loop]] as const as [name, ms] (name)}
        <Text size="sm">{name}: {ms.toFixed(1)} ms (median)</Text>
        <div class="bar" style:inline-size={`${(ms / widest) * 100}%`}></div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .race { display: grid; gap: 1.25rem; overflow-wrap: anywhere; }
  .lanes { display: grid; gap: 1rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr)); }
  .times { display: grid; gap: 0.35rem; min-block-size: 6rem; align-content: start; }
  .bar { block-size: 0.75rem; background: var(--tx-primary); border-radius: var(--tx-shape-radius-sm); }
</style>
