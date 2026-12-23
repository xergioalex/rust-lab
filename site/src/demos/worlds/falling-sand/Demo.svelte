<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import World from '@kit/stage/World.svelte';
import { Switch } from 'texuli/choice';

let { wasm, still }: DemoProps = $props();
const materials = [
  { value: '1', label: 'Sand' },
  { value: '2', label: 'Water' },
  { value: '3', label: 'Wood' },
  { value: '5', label: 'Plant' },
  { value: '4', label: 'Fire' },
  { value: '0', label: 'Eraser' },
] as const;
let material = $state<(typeof materials)[number]['value']>('4');
let radius = $state(4);
let taps = $state(true);
</script>

<div class="page">
  <Choices label="Material" options={materials} bind:value={material} />
  <World
    {wasm} {still} config={[1]} width={320} height={200} ahead={300} pixelated
    label="A small world of sand, water, wood, plants and fire" touch="Hold to pour the material"
    input={({ pointer }) => [Number(pointer.down), pointer.x, pointer.y, Number(material), radius, Number(taps)]}
  />
  <div class="dials">
    <Dial label="Size of the hand" bind:value={radius} min={1} max={16} />
    <Switch bind:checked={taps} label="Sand and water from above" />
  </div>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .dials { display: grid; gap: 0.75rem 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); }
</style>
