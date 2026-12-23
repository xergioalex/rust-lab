<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Stat } from 'texuli/stat';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
let visits = $state(500);
let people = $state(200);
let bits = $state(10);
let seed = $state(1);
$effect(() => program.run(`${visits * 1000} ${people * 1000} ${bits} ${seed}`));
interface Report {
  exact: number;
  estimate: number;
  exact_bytes: number;
  sketch_bytes: number;
  drawers: number[];
}
const number = (value: number) => Math.round(value).toLocaleString('en');
const size = (bytes: number) =>
  bytes < 1024
    ? `${bytes} B`
    : bytes < 1 << 20
      ? `${(bytes / 1024).toFixed(0)} KB`
      : `${(bytes / (1 << 20)).toFixed(1)} MB`;
let canvas = $state<HTMLCanvasElement>();
$effect(() => {
  if (!canvas || !program.text.startsWith('{')) return;
  const { drawers } = JSON.parse(program.text) as Report;
  const columns = 2 ** Math.ceil(bits / 2);
  canvas.width = columns;
  canvas.height = Math.ceil(drawers.length / columns);
  const context = canvas.getContext('2d');
  if (!context) return;
  context.fillStyle = getComputedStyle(canvas).color;
  drawers.forEach((zeros, i) => {
    context.globalAlpha = Math.min(zeros / 22, 1);
    context.fillRect(i % columns, Math.floor(i / columns), 1, 1);
  });
});
$effect(() => () => program.close());
</script>

<div class="page">
  <div class="dials">
    <Dial label="Visits, in thousands" bind:value={visits} min={1} max={2000} />
    <Dial label="Possible people, in thousands" bind:value={people} min={1} max={2000} />
    <Dial label="Drawers, as a power of two" bind:value={bits} min={4} max={14} />
    <Dial label="Seed" bind:value={seed} min={1} max={100} />
  </div>
  <Outcome {program}>
    {#snippet children(answer)}
      {const report = $derived(JSON.parse(answer) as Report)}
      {const error = $derived((report.estimate / report.exact - 1) * 100)}
      <div class="stats">
        <Stat label={`Remembering everyone: ${size(report.exact_bytes)} or more`} value={number(report.exact)} />
        <Stat label={`With ${number(report.sketch_bytes)} drawers: ${size(report.sketch_bytes)}`} value={number(report.estimate)} />
        <Stat label={`Error. The usual one is ±${(104 / Math.sqrt(report.sketch_bytes)).toFixed(1)}%`} value={`${error > 0 ? '+' : ''}${error.toFixed(2)}%`} />
      </div>
      <canvas bind:this={canvas} width="32" height="32" aria-label="The drawers. A darker one has seen a rarer number."></canvas>
      <Text size="sm" tone="muted">This is all it remembers. A stronger square has seen a rarer number.</Text>
    {/snippet}
  </Outcome>
</div>

<style>
  .page { display: grid; gap: 1.25rem; }
  .dials { display: grid; gap: 0.75rem 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); }
  .stats { display: grid; gap: 1rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr)); }
  canvas { inline-size: min(100%, 16rem); block-size: auto; image-rendering: pixelated; color: var(--tx-link); border: 1px solid var(--tx-border); }
</style>
