<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import Race from '@kit/stage/Race.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import { Alert } from 'texuli/alert';
import { Button } from 'texuli/button';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const WIDTH = 720;
const HEIGHT = 480;
const program = new Program(() => wasm);
const pairs = new Program(() => wasm);
const single = new Program(() => wasm);
const places = [
  { label: 'Everything', x: -0.6, y: 0, span: 3.2, steps: 300 },
  { label: 'Seahorses', x: -0.743643887037, y: 0.131825904205, span: 0.004, steps: 1200 },
  { label: 'Elephants', x: 0.2925755, y: -0.0149977, span: 0.008, steps: 800 },
  { label: 'A copy of itself', x: -1.7685, y: 0.0017, span: 0.04, steps: 800 },
];
let view = $state({ x: -0.6, y: 0, span: 3.2, steps: 300 });
let canvas = $state<HTMLCanvasElement>();
const order = $derived(`${WIDTH} ${HEIGHT} ${view.x} ${view.y} ${view.span} ${view.steps}`);
const lanes = $derived([
  { name: 'Two points at a time', program: pairs, input: `${order} pairs` },
  { name: 'One by one', program: single, input: `${order} single` },
]);
$effect(() => program.run(`${order} pairs`));
$effect(() => {
  const { output } = program;
  if (output)
    canvas
      ?.getContext('2d')
      ?.putImageData(
        new ImageData(new Uint8ClampedArray(output.slice().buffer), WIDTH, HEIGHT),
        0,
        0,
      );
});
$effect(() => () => {
  for (const each of [program, pairs, single]) each.close();
});

/** Zooms and keeps the point under the pointer in its place. */
function zoom(factor: number, u = 0.5, v = 0.5) {
  const span = Math.min(4, Math.max(1e-15, view.span * factor));
  view.x += (u - 0.5) * (view.span - span);
  view.y += ((v - 0.5) * (view.span - span) * HEIGHT) / WIDTH;
  view.span = span;
}
const move = (dx: number, dy: number) => {
  view.x += dx * view.span;
  view.y += (dy * view.span * HEIGHT) / WIDTH;
};
let last: { x: number; y: number } | undefined;
let dragged = false;
const at = (event: MouseEvent) => {
  const box = (event.currentTarget as Element).getBoundingClientRect();
  return { x: (event.clientX - box.left) / box.width, y: (event.clientY - box.top) / box.height };
};
function drag(event: PointerEvent) {
  if (!last) return;
  const now = at(event);
  if (Math.hypot(now.x - last.x, now.y - last.y) < 0.005 && !dragged) return;
  dragged = true;
  move(last.x - now.x, last.y - now.y);
  last = now;
}
function click(event: MouseEvent) {
  const { x, y } = at(event);
  if (!dragged) zoom(event.shiftKey ? 2 : 0.5, x, y);
}
const KEYS: Record<string, () => void> = {
  ArrowLeft: () => move(-0.1, 0),
  ArrowRight: () => move(0.1, 0),
  ArrowUp: () => move(0, -0.1),
  ArrowDown: () => move(0, 0.1),
  '+': () => zoom(0.7),
  '=': () => zoom(0.7),
  '-': () => zoom(1.4),
};
function press(event: KeyboardEvent) {
  const action = KEYS[event.key];
  if (!action) return;
  event.preventDefault();
  action();
}
</script>

<div class="page">
  <div class="row">{#each places as { label, ...place } (label)}<Button size="sm" variant="secondary" onclick={() => { view = place; }}>{label}</Button>{/each}</div>
  <div data-state={program.crash ? 'crash' : program.output ? 'done' : 'waiting'}>
    {#if program.crash}<Alert tone="error" title="The picture stopped">{program.crash.message}</Alert>{/if}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_no_interactive_element_to_noninteractive_role -->
    <canvas
      bind:this={canvas} width={WIDTH} height={HEIGHT} tabindex="0" role="application"
      aria-label="The Mandelbrot set. Click to go in, drag to move. With the keyboard: arrows, plus and minus."
      onpointerdown={(event) => { last = at(event); dragged = false; event.currentTarget.setPointerCapture(event.pointerId); }}
      onpointermove={drag} onpointerup={() => { last = undefined; }} onpointercancel={() => { last = undefined; }}
      onclick={click} onkeydown={press}
    ></canvas>
  </div>
  <div class="row">
    <Button size="sm" onclick={() => zoom(0.5)}>Closer</Button>
    <Button size="sm" variant="outline" onclick={() => zoom(2)}>Farther</Button>
    <Text size="sm" tone="muted" tabular>{(3.2 / view.span).toLocaleString('en', { maximumSignificantDigits: 3 })} times closer, {(program.ms ?? 0).toFixed(0)} ms</Text>
  </div>
  {#if view.span < 2e-13}<Text>These squares are not in the set. Between two neighbors there is no other number of 64 bits left.</Text>{/if}
  <Dial label="Patience, in steps" bind:value={view.steps} min={50} max={3000} step={50} />
  <Race {lanes} rounds={5} />
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; }
  canvas { display: block; inline-size: 100%; block-size: auto; border-radius: var(--tx-shape-radius-md); cursor: zoom-in; touch-action: none; }
</style>
