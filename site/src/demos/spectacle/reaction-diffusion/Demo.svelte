<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import World from '@kit/stage/World.svelte';

let { wasm, still }: DemoProps = $props();
const skins = [
  { value: 'leopard', label: 'Leopard', look: 0, food: 35, hunger: 65 },
  { value: 'dots', label: 'Dots', look: 1, food: 30, hunger: 62 },
  { value: 'maze', label: 'Maze', look: 2, food: 54.5, hunger: 62 },
  { value: 'finger', label: 'Fingerprint', look: 0, food: 22, hunger: 51 },
  { value: 'restless', label: 'Restless', look: 1, food: 14, hunger: 54 },
];
const tools = [
  { value: 'drop', label: 'Drop' },
  { value: 'clean', label: 'Clean' },
] as const;
let skin = $state('leopard');
let tool = $state<(typeof tools)[number]['value']>('drop');
const chosen = $derived(skins.findIndex((each) => each.value === skin));
let food = $derived(skins[chosen]?.food ?? 35);
let hunger = $derived(skins[chosen]?.hunger ?? 65);
const config = $derived([1, skins[chosen]?.look ?? 0, chosen]);
</script>

<div class="page">
  <Choices label="Skin" bind:value={skin} options={skins} />
  <World {wasm} {still} {config} width={360} height={224} ahead={120} label="Spots that grow and divide until they fill the skin"
    touch="Press to paint on the skin"
    input={({ pointer }) => [food / 1000, hunger / 1000, 16, pointer.down ? (tool === 'drop' ? 1 : -1) : 0, pointer.x, pointer.y]} />
  <Choices label="Your hand" bind:value={tool} options={tools} />
  <div class="dials">
    <Dial label="Food that arrives" bind:value={food} min={10} max={80} step={0.5} />
    <Dial label="Hunger" bind:value={hunger} min={40} max={70} step={0.5} />
  </div>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .dials { display: grid; gap: 0.75rem 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); }
</style>
