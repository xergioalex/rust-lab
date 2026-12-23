<script lang="ts">
import { type LabModule, load } from '@kit/bridge/index.ts';
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import { Alert } from 'texuli/alert';
import { Button } from 'texuli/button';
import { Toggle } from 'texuli/toggle';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const waves = [
  { value: 'saw', label: 'Saw' },
  { value: 'square', label: 'Square' },
  { value: 'triangle', label: 'Triangle' },
  { value: 'sine', label: 'Sine' },
] as const;
const keys = ['C', 'D', 'E', 'F', 'G', 'A', 'B', 'C'].map((name, i) => ({
  name,
  note: 60 + ([0, 2, 4, 5, 7, 9, 11, 12][i] ?? 0),
}));
const rows = [
  { name: 'high C', note: 72 },
  { name: 'A', note: 69 },
  { name: 'G', note: 67 },
  { name: 'E', note: 64 },
  { name: 'D', note: 62 },
  { name: 'C', note: 60 },
];
const BEATS = 8;
const BEAT = 0.22;

let wave = $state<(typeof waves)[number]['value']>('saw');
let cutoff = $state(55);
let ring = $state(0.45);
let attack = $state(0.01);
let decay = $state(0.25);
let sustain = $state(0.35);
let release = $state(0.25);
let voices = $state(3);
let echo = $state(0.35);
let grid = $state(
  rows.map((_, row) =>
    Array.from({ length: BEATS }, (_, beat) => [5, 3, 2, 3, 0, 2, 1, 3][beat] === row),
  ),
);

let lab = $state<LabModule>();
let problem = $state('');
let line = $state('');
let close = $state('');
let ms = $state(0);
let playing = $state(false);
let audio: AudioContext | undefined;
const sources = new Set<AudioBufferSourceNode>();

/** From 80 to 12,000 hertz. The ear counts in multiples, so the dial does too. */
const hertz = $derived(80 * 150 ** (cutoff / 100));
const sound = $derived(
  [wave, hertz.toFixed(0), ring, attack, decay, sustain, release, voices, echo].join(' '),
);

$effect(() => {
  load(wasm).then(
    (module) => {
      lab = module;
    },
    () => {
      problem = 'The module did not load. Check your connection and start over.';
    },
  );
  return () => {
    void audio?.close();
  };
});

function render(notes: string[]): Float32Array<ArrayBuffer> {
  if (!lab) return new Float32Array();
  const start = performance.now();
  const answer = lab.bytes(new TextEncoder().encode([sound, ...notes].join('\n')));
  ms = performance.now() - start;
  return new Float32Array(answer.buffer as ArrayBuffer);
}

/** The lowest and the highest sample of each column. */
function draw(samples: Float32Array, columns: number): string {
  const size = Math.max(1, Math.floor(samples.length / columns));
  // As tall as the frame allows, so a soft sound can also be seen.
  const scale = 46 / samples.reduce((most, value) => Math.max(most, Math.abs(value)), 0.001);
  let path = '';
  for (let x = 0; x < columns; x++) {
    const part = samples.subarray(x * size, (x + 1) * size);
    if (part.length === 0) break;
    let low = 1;
    let high = -1;
    for (const value of part) {
      low = Math.min(low, value);
      high = Math.max(high, value);
    }
    path += `${x === 0 ? 'M' : 'L'}${x} ${(50 - high * scale).toFixed(1)}L${x} ${(50 - low * scale).toFixed(1)}`;
  }
  return path;
}

// One note shows the sound, before anybody plays it.
$effect(() => {
  if (!lab) return;
  const samples = render(['57 0 0.5']);
  line = draw(samples, 300);
  close = draw(samples.subarray(6000, 7800), 300);
});

function play(notes: string[]): AudioBufferSourceNode | undefined {
  const samples = render(notes);
  if (samples.length === 0) return;
  // The browser only allows sound after a click, and this is one.
  audio ??= new AudioContext();
  void audio.resume();
  const buffer = audio.createBuffer(1, samples.length, 44_100);
  buffer.copyToChannel(samples, 0);
  const source = audio.createBufferSource();
  source.buffer = buffer;
  source.connect(audio.destination);
  source.onended = () => {
    sources.delete(source);
    if (sources.size === 0) playing = false;
  };
  sources.add(source);
  source.start();
  return source;
}

function melody() {
  if (playing) {
    for (const source of sources) source.stop();
    playing = false;
    return;
  }
  const notes: string[] = [];
  for (let beat = 0; beat < BEATS * 4; beat++) {
    grid.forEach((row, i) => {
      if (row[beat % BEATS])
        notes.push(`${(rows[i]?.note ?? 60) - 12} ${(beat * BEAT).toFixed(2)} ${BEAT * 0.8}`);
    });
  }
  if (notes.length > 0 && play(notes.slice(0, 64))) playing = true;
}
</script>

<div class="page" data-state={problem ? 'crash' : line ? 'done' : 'waiting'}>
  {#if problem}<Alert tone="error" title="The synthesizer stopped">{problem}</Alert>{/if}
  <Choices label="Wave" bind:value={wave} options={waves} />
  <div class="views">
    <figure><svg viewBox="0 0 300 100" preserveAspectRatio="none" aria-hidden="true"><path d={line} /></svg><figcaption><Text size="sm" tone="muted">The whole note</Text></figcaption></figure>
    <figure><svg viewBox="0 0 300 100" preserveAspectRatio="none" aria-hidden="true"><path d={close} /></svg><figcaption><Text size="sm" tone="muted">Very close, 0.04 seconds</Text></figcaption></figure>
  </div>
  <div class="keys" role="group" aria-label="Keyboard">
    {#each keys as { name, note } (note)}<Button variant="outline" onclick={() => play([`${note} 0 0.35`])} aria-label={note === 72 ? 'high C' : name}>{name}</Button>{/each}
  </div>
  <div class="dials">
    <Dial label="Filter, how open" bind:value={cutoff} min={0} max={100} />
    <Dial label="Whistle of the filter" bind:value={ring} min={0} max={1} step={0.05} />
    <Dial label="Attack, in seconds" bind:value={attack} min={0.01} max={1} step={0.01} />
    <Dial label="Decay, in seconds" bind:value={decay} min={0.01} max={1} step={0.01} />
    <Dial label="What stays" bind:value={sustain} min={0} max={1} step={0.05} />
    <Dial label="Release, in seconds" bind:value={release} min={0.01} max={2} step={0.01} />
    <Dial label="Voices" bind:value={voices} min={1} max={7} />
    <Dial label="Echo" bind:value={echo} min={0} max={0.8} step={0.05} />
  </div>
  <div class="grid" role="group" aria-label="Melody">
    {#each rows as { name, note }, row (note)}
      <Text as="span" size="xs" tone="muted" aria-hidden="true">{name.replace('high ', '')}</Text>
      {#each { length: BEATS }, beat (beat)}
        <Toggle size="sm" variant="outline" class="beat" aria-label={`${name}, beat ${beat + 1}`} pressed={grid[row]?.[beat] ?? false}
          onPressedChange={(on) => { const line = grid[row]; if (line) line[beat] = on; }}><span></span></Toggle>
      {/each}
    {/each}
  </div>
  <div class="row">
    <Button onclick={melody}>{playing ? 'Stop' : 'Play the melody'}</Button>
    <Text size="sm" tone="muted" tabular>The last sound took {ms.toFixed(1)} ms to compute.</Text>
  </div>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .views, .dials { display: grid; gap: 0.75rem 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); }
  figure { margin: 0; display: grid; gap: 0.25rem; }
  svg { inline-size: 100%; block-size: 6rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); }
  path { fill: none; stroke: var(--tx-primary); stroke-width: 1.5; vector-effect: non-scaling-stroke; }
  .keys { display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 0.25rem; }
  .keys :global(button) { min-inline-size: 0; padding-inline: 0; min-block-size: 4.5rem; align-items: end; padding-block-end: 0.5rem; }
  .grid { display: grid; align-items: center; grid-template-columns: 1rem repeat(8, minmax(0, 1fr)); gap: 0.25rem; max-inline-size: 34rem; }
  .grid :global(.beat) { min-inline-size: 0; inline-size: 100%; padding: 0; }
  .grid :global(.beat[aria-pressed="true"]) { background: var(--tx-primary); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 0.75rem; }
</style>
