<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import World from '@kit/stage/World.svelte';
import { Text } from 'texuli/typography';

let { wasm, still }: DemoProps = $props();
const starts = [
  { value: '0', label: 'Soup' },
  { value: '1', label: 'Glider guns' },
  { value: '2', label: 'Six cells' },
] as const;
let start = $state<(typeof starts)[number]['value']>('0');
let speed = $state(1);
const config = $derived([1, Number(start)]);
</script>

<div class="page">
  <Choices label="Start with" options={starts} bind:value={start} />
  <World
    {wasm} {still} {config} width={1024} height={1024} ahead={start === '2' ? 300 : 60}
    label="The Game of Life, with 1,048,576 cells" touch="Hold to release gliders"
    input={({ pointer }) => [speed, Number(pointer.down), pointer.x, pointer.y]}
  />
  <Dial label="Generations per picture" bind:value={speed} min={1} max={32} />
  <Text>That is <strong>{(1024 * 1024 * speed).toLocaleString('en')}</strong> cells decided per picture.</Text>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
</style>
