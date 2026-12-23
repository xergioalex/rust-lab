<script lang="ts">
import { type LabModule, load } from '@kit/bridge/index.ts';
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import World, { type Moment } from '@kit/stage/World.svelte';
import { Text } from 'texuli/typography';

let { wasm, still }: DemoProps = $props();
const RATE = 60;
const SECONDS = 2;
const feelings = [
  { value: 'exact', label: 'Exact', stiffness: 220, friction: 30, mass: 1 },
  { value: 'playful', label: 'Playful', stiffness: 260, friction: 12, mass: 1 },
  { value: 'nervous', label: 'Nervous', stiffness: 700, friction: 8, mass: 1 },
  { value: 'heavy', label: 'Heavy', stiffness: 120, friction: 18, mass: 4 },
  { value: 'honey', label: 'Honey', stiffness: 60, friction: 40, mass: 1 },
];
let feeling = $state('playful');
const chosen = $derived(feelings.find((each) => each.value === feeling));
let stiffness = $derived(chosen?.stiffness ?? 260);
let friction = $derived(chosen?.friction ?? 12);
let mass = $derived(chosen?.mass ?? 1);
let balls = $state(6);
const config = $derived([balls, 0.5, 0.5]);
/** Below 1 it bounces, at 1 it arrives as soon as it can, above 1 it drags. */
const balance = $derived(friction / (2 * Math.sqrt(stiffness * mass)));
const verdict = $derived(
  balance < 0.98
    ? 'It goes past the goal and comes back.'
    : balance < 1.1
      ? 'It arrives as fast as it can without going past.'
      : 'It never goes past, and it takes its time.',
);

let lab = $state<LabModule>();
$effect(() => {
  load(wasm).then(
    (module) => {
      lab = module;
    },
    () => {},
  );
});
/** The same Rust spring, with one ball that goes from 0 to 1. */
const curve = $derived.by(() => {
  if (!lab) return '';
  const world = lab.simulate([1, 0, 0]);
  let path = 'M0 160';
  for (let i = 1; i <= SECONDS * RATE; i++) {
    world.step([1 / RATE, 1, 0, stiffness, friction, mass]);
    const [x = 0] = new Float32Array(world.draw().buffer as ArrayBuffer);
    path += `L${((i / (SECONDS * RATE)) * 400).toFixed(1)} ${(160 - x * 80).toFixed(1)}`;
  }
  world.stop();
  return path;
});

const COLORS = [
  '#f97316',
  '#fb923c',
  '#fdba74',
  '#fcd9b0',
  '#e7d8c9',
  '#cbbfb4',
  '#a8a09a',
  '#8a8480',
];
/** Where they go while nobody touches them, a new place every 1.5 seconds. */
const PLACES = [
  [0.8, 0.35],
  [0.5, 0.7],
  [0.2, 0.3],
  [0.5, 0.5],
];
let steps = 0;
function input({ pointer }: Moment): number[] {
  const place = PLACES[Math.floor(steps++ / (RATE * 1.5)) % PLACES.length] ?? [0.5, 0.5];
  const goal = pointer.down || pointer.here ? [pointer.x, pointer.y] : place;
  return [1 / RATE, ...goal, stiffness, friction, mass];
}
function paint(context: CanvasRenderingContext2D, data: Uint8Array) {
  const { width, height } = context.canvas;
  const numbers = new Float32Array(data.buffer as ArrayBuffer);
  context.fillStyle = '#0c080e';
  context.fillRect(0, 0, width, height);
  context.strokeStyle = '#57504a';
  context.lineWidth = 3;
  context.beginPath();
  for (let i = 0; i < numbers.length; i += 4)
    context.lineTo((numbers[i] ?? 0) * width, (numbers[i + 1] ?? 0) * height);
  context.stroke();
  // From the last to the first, so the first stays in front.
  for (let i = numbers.length - 4; i >= 0; i -= 4) {
    const [x = 0, y = 0, vx = 0, vy = 0] = numbers.subarray(i, i + 4);
    const speed = Math.min(0.5, Math.hypot(vx * width, vy * height) / 9000);
    context.save();
    context.translate(x * width, y * height);
    context.rotate(Math.atan2(vy * height, vx * width));
    // It stretches when it runs, and keeps its area.
    context.scale(1 + speed, 1 / (1 + speed));
    context.fillStyle = COLORS[(i / 4) % COLORS.length] ?? '#f97316';
    context.beginPath();
    context.arc(0, 0, 40 - i * 0.55, 0, Math.PI * 2);
    context.fill();
    context.restore();
  }
}
</script>

<div class="page">
  <Choices label="How it feels" bind:value={feeling} options={feelings} />
  <World {wasm} {still} {config} {paint} {input} rate={RATE} ahead={14} mark={false} width={960} height={480}
    label="A chain of balls joined by springs" touch="Move over it and the balls follow" />
  <div class="dials">
    <Dial label="Stiffness" bind:value={stiffness} min={20} max={900} step={10} />
    <Dial label="Friction" bind:value={friction} min={1} max={60} />
    <Dial label="Mass" bind:value={mass} min={0.5} max={6} step={0.5} />
    <Dial label="Balls" bind:value={balls} min={1} max={12} />
  </div>
  <figure>
    <svg viewBox="0 0 400 200" role="img" aria-label={`The way from the start to the goal in ${SECONDS} seconds. ${verdict}`}>
      <line x1="0" x2="400" y1="80" y2="80" /><path d={curve} />
    </svg>
    <figcaption><Text size="sm" tone="muted">The first ball in the {SECONDS} seconds after you let go. The dashed line is the goal.</Text></figcaption>
  </figure>
  <Text tabular>Balance: <strong>{balance.toFixed(2)}</strong>. {verdict}</Text>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .dials { display: grid; gap: 0.75rem 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); }
  figure { margin: 0; display: grid; gap: 0.5rem; }
  svg { inline-size: 100%; max-inline-size: 40rem; block-size: auto; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); }
  line { stroke: var(--tx-muted-foreground); stroke-dasharray: 4 4; }
  path { fill: none; stroke: var(--tx-primary); stroke-width: 2.5; stroke-linejoin: round; }
</style>
