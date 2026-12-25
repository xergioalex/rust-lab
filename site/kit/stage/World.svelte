<script lang="ts" module>
/** Where the visitor points, from 0 to 1. */
export interface Pointer {
  x: number;
  y: number;
  down: boolean;
  /** False when the pointer is somewhere else. */
  here: boolean;
}

/** What the page knows when it prepares the next step. */
export interface Moment {
  pointer: Pointer;
  /** How long the last step took, in milliseconds. */
  ms: number;
}
</script>

<script lang="ts">
import { untrack } from 'svelte';
import { Alert } from 'texuli/alert';
import { Button } from 'texuli/button';
import { Text } from 'texuli/typography';
import { Crash, load, type Simulation } from '../bridge/index.ts';

interface Props {
  wasm: string;
  /** The visitor asked for less movement: show one moment and wait. */
  still: boolean;
  label: string;
  /** Size of the picture that the module draws. */
  width: number;
  height: number;
  /** A change starts the world again. */
  config: number[];
  /** The numbers for the next step. */
  input: (moment: Moment) => number[];
  /** Steps before the first picture when it does not move. */
  ahead?: number;
  pixelated?: boolean;
  /** The pointer has something to do here. */
  touch?: string;
  /** Called after each picture. */
  onstep?: () => void;
  /** For a module that answers data and not pixels: draws it here. */
  paint?: (context: CanvasRenderingContext2D, data: Uint8Array) => void;
  /** Steps per second. Without it, one step for each picture of the screen. */
  rate?: number;
  /** A circle where the visitor points. */
  mark?: boolean;
}
let { wasm, still, label, width, height, config, input, ahead = 60, pixelated = false, touch, onstep, paint, rate, mark = true }: Props = $props();

let canvas = $state<HTMLCanvasElement>();
let paused = $state(untrack(() => still));
let visible = $state(true);
let phase = $state<'waiting' | 'done' | 'crash'>('waiting');
let problem = $state('');
let ms = $state(0);
let world: Simulation | undefined;
let steps = 0;
const pointer: Pointer = $state({ x: 0.5, y: 0.5, down: false, here: false });
const key = $derived(JSON.stringify(config));

function advance(count: number) {
  if (!world || !canvas) return;
  try {
    const start = performance.now();
    for (let i = 0; i < count; i++) world.step(input({ pointer, ms }));
    const picture = world.draw();
    const context = canvas.getContext('2d');
    if (context && paint) paint(context, picture);
    else context?.putImageData(
      new ImageData(new Uint8ClampedArray(picture.buffer as ArrayBuffer), width, height), 0, 0);
    // The page waits for each step, so this is also the cost for the visitor.
    ms = (performance.now() - start) / count;
    steps += count;
    phase = 'done';
    onstep?.();
  } catch (error) {
    phase = 'crash';
    problem = error instanceof Crash ? error.message : 'The world stopped.';
    world = undefined;
  }
}

$effect(() => {
  void key;
  let current = true;
  steps = 0;
  load(wasm).then(
    (module) => {
      if (!current) return;
      world = module.simulate(untrack(() => config));
      untrack(() => advance(paused ? ahead : 1));
    },
    () => {
      if (!current) return;
      phase = 'crash';
      problem = 'The module did not load. Check your connection and start over.';
    },
  );
  return () => {
    current = false;
    world?.stop();
    world = undefined;
  };
});

$effect(() => {
  if (!canvas) return;
  const observer = new IntersectionObserver(([entry]) => { visible = entry?.isIntersecting ?? true; });
  observer.observe(canvas);
  return () => observer.disconnect();
});

const moving = $derived(!paused && visible && phase !== 'crash');
$effect(() => {
  if (!moving) return;
  let frame = requestAnimationFrame(function next() {
    untrack(() => {
      glide();
      const count = due(performance.now());
      if (count > 0) advance(count);
    });
    frame = requestAnimationFrame(next);
  });
  return () => cancelAnimationFrame(frame);
});

let last = 0;
/** The steps that this picture needs, on a screen of 60 or of 144 per second. */
function due(now: number): number {
  if (!rate) return 1;
  const step = 1000 / rate;
  // After a pause the world does not run to recover the time.
  if (now - last > step * 6) last = now - step;
  const count = Math.floor((now - last) / step + 0.05);
  last += count * step;
  return count;
}

/** A paused world still answers to the visitor. */
const nudge = () => { if (paused) advance(1); };

function point(event: PointerEvent) {
  if (!canvas) return;
  const box = canvas.getBoundingClientRect();
  pointer.x = (event.clientX - box.left) / box.width;
  pointer.y = (event.clientY - box.top) / box.height;
  pointer.here = true;
  if (event.type === 'pointerdown') {
    pointer.down = true;
    canvas.setPointerCapture(event.pointerId);
  }
  if (pointer.down) nudge();
}
function release() {
  pointer.down = false;
}

const ARROWS: Record<string, [number, number]> = {
  ArrowLeft: [-0.03, 0],
  ArrowRight: [0.03, 0],
  ArrowUp: [0, -0.03],
  ArrowDown: [0, 0.03],
};
const held = new Set<string>();
function walk([x, y]: [number, number], size: number) {
  pointer.x = Math.min(1, Math.max(0, pointer.x + x * size));
  pointer.y = Math.min(1, Math.max(0, pointer.y + y * size));
  pointer.here = true;
}
/** While an arrow is held, the pointer moves with every picture. */
function glide() {
  for (const name of held) walk(ARROWS[name] as [number, number], 0.6);
}
function press(event: KeyboardEvent) {
  const arrow = ARROWS[event.key];
  if (arrow) {
    if (paused || !held.has(event.key)) walk(arrow, 1);
    held.add(event.key);
  } else if (event.key === ' ') pointer.down = true;
  else return;
  event.preventDefault();
  nudge();
}
</script>

<div class="world" data-state={phase}>
  {#if phase === 'crash'}<Alert tone="error" title="The world stopped">{problem}</Alert>{/if}
  <div class="frame">
    {#if touch}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_no_interactive_element_to_noninteractive_role -->
      <canvas
        bind:this={canvas} {width} {height} class={['touch', { pixelated }]} tabindex="0" role="application"
        aria-label={`${label}. ${touch}. With the keyboard: arrows to move, space to use.`}
        onpointerdown={point} onpointermove={point} onpointerup={release} onpointercancel={release}
        onpointerleave={() => { pointer.here = false; }} onkeydown={press} onkeyup={(event) => { held.delete(event.key); if (event.key === ' ') release(); }}
        onblur={() => { release(); held.clear(); pointer.here = false; }}
      ></canvas>
      {#if mark && pointer.here}<i style:inset-inline-start={`${pointer.x * 100}%`} style:inset-block-start={`${pointer.y * 100}%`}></i>{/if}
    {:else}
      <!-- svelte-ignore a11y_no_interactive_element_to_noninteractive_role -->
      <canvas bind:this={canvas} {width} {height} class={{ pixelated }} role="img" aria-label={label}></canvas>
    {/if}
  </div>
  <div class="bar">
    <Button size="sm" variant="outline" onclick={() => { paused = !paused; }}>{paused ? 'Play' : 'Pause'}</Button>
    {#if paused}<Button size="sm" variant="ghost" onclick={() => advance(1)}>One step</Button>{/if}
    <Text size="sm" tone="muted" tabular aria-hidden="true">{ms.toFixed(1)} ms per picture</Text>
  </div>
</div>

<style>
  .world { display: grid; gap: 0.75rem; min-inline-size: 0; }
  .frame { position: relative; overflow: hidden; border-radius: var(--tx-shape-radius-md); }
  canvas { display: block; inline-size: 100%; block-size: auto; border-radius: var(--tx-shape-radius-md); background: var(--tx-foreground); }
  .touch { touch-action: none; cursor: crosshair; }
  .pixelated { image-rendering: pixelated; }
  i { position: absolute; inline-size: 1.25rem; block-size: 1.25rem; translate: -50% -50%; border: 2px solid; border-radius: 50%; mix-blend-mode: difference; filter: invert(1); pointer-events: none; }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 0.75rem; min-block-size: 2.25rem; }
</style>
