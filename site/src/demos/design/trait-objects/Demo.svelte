<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import Race from '@kit/stage/Race.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const known = new Program(() => wasm);
const dynamic = new Program(() => wasm);
let thousands = $state(20);
const lanes = $derived([
  { name: 'Static: total<S: Shape>', program: known, input: `static ${thousands * 1000}` },
  { name: 'Dynamic: Box<dyn Shape>', program: dynamic, input: `dynamic ${thousands * 1000}` },
]);
$effect(() => {
  for (const lane of lanes) lane.program.run(lane.input);
});
$effect(() => () => {
  known.close();
  dynamic.close();
});
</script>

<div class="page">
  <Text>Add the areas of 1,000 squares and rectangles, {(thousands * 1000).toLocaleString('en')} times.</Text>
  <Dial label="Rounds, in thousands" bind:value={thousands} min={1} max={100} />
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
