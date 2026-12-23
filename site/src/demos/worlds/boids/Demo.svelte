<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import World from '@kit/stage/World.svelte';

let { wasm, still }: DemoProps = $props();
const moods = [
  { value: '1', label: 'They follow you' },
  { value: '-2', label: 'They fear you' },
] as const;
let mood = $state<(typeof moods)[number]['value']>('-2');
let birds = $state(10);
let apart = $state(35);
let alike = $state(6);
let together = $state(12);
</script>

<div class="page">
  <Choices label="The pointer" options={moods} bind:value={mood} />
  <World
    {wasm} {still} config={[1, birds * 1000]} width={800} height={500} ahead={300}
    label={`A flock of ${birds},000 birds`} touch="Move over the flock"
    input={({ pointer }) => [apart / 100, alike / 100, together / 10000, pointer.here ? Number(mood) : 0, pointer.x, pointer.y]}
  />
  <div class="dials">
    <Dial label="Birds, in thousands" bind:value={birds} min={1} max={20} />
    <Dial label="Keep some distance" bind:value={apart} min={0} max={100} />
    <Dial label="Fly like the neighbors" bind:value={alike} min={0} max={30} />
    <Dial label="Stay together" bind:value={together} min={0} max={60} />
  </div>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .dials { display: grid; gap: 0.75rem 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); }
</style>
