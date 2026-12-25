<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import World from '@kit/stage/World.svelte';
import { Text } from 'texuli/typography';

let { wasm, still }: DemoProps = $props();
const meetings = [
  { value: '0.5', label: 'They embrace' },
  { value: '0.9', label: 'They crash' },
  { value: '0', label: 'They fall' },
] as const;
let meeting = $state<(typeof meetings)[number]['value']>('0.5');
let thousands = $state(6);
let haste = $state(0.8);
const stars = $derived(thousands * 1000);
const config = $derived([1, stars, Number(meeting)]);
</script>

<div class="page">
  <Choices label="The meeting" bind:value={meeting} options={meetings} />
  <World {wasm} {still} {config} width={800} height={500} ahead={250} label="Two galaxies that turn, meet and mix"
    touch="Press to pull the stars with your hand"
    input={({ pointer }) => [haste, pointer.down ? 9000 : 0, pointer.x, pointer.y]} />
  <div class="dials">
    <Dial label="Stars, in thousands" bind:value={thousands} min={1} max={10} />
    <Dial label="Haste" bind:value={haste} min={0.2} max={1.5} step={0.1} />
  </div>
  <Text>If each star looked at all the others, every picture would need <strong>{(stars * (stars - 1)).toLocaleString('en')}</strong> pulls.</Text>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .dials { display: grid; gap: 0.75rem 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); }
</style>
