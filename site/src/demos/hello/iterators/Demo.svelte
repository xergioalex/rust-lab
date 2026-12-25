<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import Race from '@kit/stage/Race.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const chain = new Program(() => wasm);
const loop = new Program(() => wasm);
let millions = $state(10);
let step = $state(3);
const limit = $derived(millions * 1_000_000);
const lanes = $derived([
  { name: 'Chain of steps', program: chain, input: `chain ${limit} ${step}` },
  { name: 'Loop by hand', program: loop, input: `loop ${limit} ${step}` },
]);
$effect(() => {
  for (const lane of lanes) lane.program.run(lane.input);
});
$effect(() => () => {
  chain.close();
  loop.close();
});
</script>

<div class="page">
  <Text>Of the numbers from 1 to {limit.toLocaleString('en')}: keep the multiples of {step}, square them, add them up.</Text>
  <Dial label="Limit, in millions" bind:value={millions} min={1} max={50} />
  <Dial label="Multiples of" bind:value={step} min={1} max={12} />
  <div class="lanes">
    {#each lanes as { name, program } (name)}
      <section aria-label={name}><Text weight="semibold">{name}</Text><Outcome {program} mono /></section>
    {/each}
  </div>
  <Race {lanes} />
</div>

<style>
  .page { display: grid; gap: 1.25rem; overflow-wrap: anywhere; }
  .lanes { display: grid; gap: 1rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr)); }
</style>
