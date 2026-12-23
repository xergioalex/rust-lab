<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import World, { type Moment } from '@kit/stage/World.svelte';
import { untrack } from 'svelte';
import { Button } from 'texuli/button';
import { Switch } from 'texuli/choice';
import { Stat } from 'texuli/stat';
import { Text } from 'texuli/typography';

let { wasm, still }: DemoProps = $props();
const WIDTH = 480;
const HEIGHT = 600;
const READY = 0;
const OVER = 2;
const WON = 3;
/** Which number of the answer holds each thing. The order is in the Rust file. */
const [PHASE, LEVEL, SCORE, LIVES, COMBO, PADDLE, HALF, SLOW, NOISES, BALLS, LEVELS] = [
  0, 1, 2, 3, 4, 5, 6, 7, 8, 13, 17,
];
const HEADER = 18;
const BRICKS = ['#c2410c', '#a8a29e', '#78716c', '#facc15', '#3f3a37'];
const GIFTS = ['Clone', 'Box', 'Arc', 'sleep'];
const levels = ['1', '2', '3', '4', '5'].map((value) => ({ value, label: `Wall ${value}` }));

let level = $state('1');
let run = $state(1);
let alone = $state(false);
let sound = $state(false);
let replaying = $state(false);
let status = $state({ phase: READY, level: 0, score: 0, lives: 3, combo: 0, levels: 5 });
let result = $state('');
/** Everything the player did: a place, a button and the autopilot, 60 times per second. */
let inputs: number[][] = [];
let moves = $state(0);
let next = 0;
let final = 0;
let noises: number[] = [];
let audio: AudioContext | undefined;
// The third number only makes the page start the game again.
const config = $derived([7, Number(level) - 1, run]);
const ended = $derived(status.phase === OVER || status.phase === WON);

function again(replay: boolean) {
  if (replay) final = status.score;
  else inputs = [];
  replaying = replay;
  next = 0;
  noises = [];
  result = '';
  status = { ...status, phase: READY };
  run += 1;
}
function input({ pointer }: Moment): number[] {
  if (replaying) return inputs[next++] ?? [0.5, 0, 0];
  const now = [pointer.x, Number(pointer.down), Number(alone)];
  if (!ended) moves = inputs.push(now);
  return now;
}
$effect(() => {
  void level;
  untrack(() => again(false));
});
$effect(() => () => {
  void audio?.close();
});

/** Short notes: a bounce, a break, a blast, a gift, a loss. */
const NOTES: [OscillatorType, number, number][] = [
  ['sine', 300, 0.05],
  ['triangle', 520, 0.08],
  ['sawtooth', 90, 0.25],
  ['sine', 880, 0.18],
  ['triangle', 140, 0.4],
];
function listen(counts: number[], combo: number) {
  counts.forEach((count, i) => {
    if (!sound || !audio || count <= (noises[i] ?? count)) return;
    const [type, pitch, seconds] = NOTES[i] ?? ['sine', 300, 0.05];
    const note = audio.createOscillator();
    const volume = audio.createGain();
    note.type = type;
    // Each brick in a row sounds a little higher.
    note.frequency.value = i === 1 ? pitch * 2 ** (Math.min(combo, 24) / 12) : pitch;
    volume.gain.setValueAtTime(0.12, audio.currentTime);
    volume.gain.exponentialRampToValueAtTime(0.001, audio.currentTime + seconds);
    note.connect(volume).connect(audio.destination);
    note.start();
    note.stop(audio.currentTime + seconds);
  });
  noises = counts;
}

function paint(context: CanvasRenderingContext2D, data: Uint8Array) {
  const numbers = new Float32Array(data.buffer as ArrayBuffer);
  const get = (index: number) => numbers[index] ?? 0;
  const now = {
    phase: get(PHASE),
    level: get(LEVEL),
    score: get(SCORE),
    lives: get(LIVES),
    combo: get(COMBO),
    levels: get(LEVELS),
  };
  if ((Object.keys(now) as (keyof typeof now)[]).some((name) => now[name] !== status[name]))
    status = now;
  listen(Array.from(numbers.subarray(NOISES, NOISES + 5)), now.combo);
  if (replaying && ended)
    result =
      now.score === final
        ? 'The same score, point by point.'
        : 'The score is different. That is a bug, please tell us.';

  let at = HEADER;
  const each = (count: number, size: number, draw: (part: Float32Array) => void) => {
    for (let i = 0; i < count; i++, at += size) draw(numbers.subarray(at, at + size));
  };
  context.setTransform(context.canvas.width / WIDTH, 0, 0, context.canvas.height / HEIGHT, 0, 0);
  context.fillStyle = '#0c080e';
  context.fillRect(0, 0, WIDTH, HEIGHT);
  const balls = at;
  at += get(BALLS) * 2;
  each(get(BALLS + 1), 3, ([x = 0, y = 0, color = 0]) => {
    context.fillStyle = BRICKS[color] ?? '#c2410c';
    context.beginPath();
    context.roundRect(x + 1.5, y + 1.5, 37, 17, 3);
    context.fill();
    context.fillStyle = '#0c080e';
    // Each kind also has a mark, not only a color.
    if (color === 1) context.fillRect(x + 8, y + 9, 24, 2);
    if (color === 2) for (const dx of [8, 18, 28]) context.fillRect(x + dx, y + 9, 4, 2);
    if (color === 3) {
      context.fillRect(x + 18.5, y + 4.5, 3, 7);
      context.fillRect(x + 18.5, y + 13, 3, 2.5);
    }
  });
  context.font = '600 12px system-ui, sans-serif';
  context.textAlign = 'center';
  context.textBaseline = 'middle';
  each(get(BALLS + 2), 3, ([x = 0, y = 0, kind = 0]) => {
    context.fillStyle = '#f5efe6';
    context.beginPath();
    context.roundRect(x - 24, y - 9, 48, 18, 9);
    context.fill();
    context.fillStyle = '#0c080e';
    context.fillText(GIFTS[kind] ?? '', x, y + 0.5);
  });
  each(get(BALLS + 3), 4, ([x = 0, y = 0, life = 0, color = 0]) => {
    if (still) return;
    context.globalAlpha = Math.max(0, life);
    context.fillStyle = BRICKS[color] ?? '#c2410c';
    context.fillRect(x - 2, y - 2, 4, 4);
  });
  context.globalAlpha = 1;
  context.fillStyle = get(SLOW) ? '#7dd3fc' : '#fff7ed';
  for (let i = 0; i < get(BALLS); i++) {
    context.beginPath();
    context.arc(get(balls + i * 2), get(balls + i * 2 + 1), 6, 0, Math.PI * 2);
    context.fill();
  }
  context.fillStyle = '#f97316';
  context.beginPath();
  context.roundRect(get(PADDLE) - get(HALF), 560, get(HALF) * 2, 12, 6);
  context.fill();
  if (now.phase === READY) {
    context.fillStyle = '#fff7ed';
    context.fillText(
      still ? 'Press Play, and then here to launch' : 'Press here, or space, to launch',
      WIDTH / 2,
      500,
    );
    context.beginPath();
    context.arc(get(PADDLE), 546, 6, 0, Math.PI * 2);
    context.fill();
  }
}
</script>

<div class="page">
  <Choices label="First wall" bind:value={level} options={levels} />
  <div class="board">
    <div class="game">
      <World {wasm} {still} {config} {input} {paint} rate={60} ahead={1} mark={false} width={WIDTH * 2} height={HEIGHT * 2}
        label="A paddle, a ball and a wall of rusty bricks" touch="Move to carry the paddle, press to launch the ball" />
    </div>
    <div class="side">
      <Stat label="Score" value={status.score.toLocaleString('en')} />
      <Stat label="Lives" value={String(status.lives)} />
      <Stat label="Wall" value={`${status.level + 1} of ${status.levels}`} />
      <Stat label="In a row" value={String(status.combo)} />
      <Switch bind:checked={sound} label="Sound" onCheckedChange={(on) => { if (on) { audio ??= new AudioContext(); void audio.resume(); } }} />
      <Switch bind:checked={alone} label="Let it play alone" />
      <div class="end" role="status">
        {#if ended}
          <Text weight="medium">{status.phase === WON ? 'You broke every wall.' : 'No lives left.'} {result}</Text>
          <Text size="sm" tone="muted" tabular>{moves.toLocaleString('en')} moves remembered</Text>
        {:else if replaying}<Text>You are watching your last game.</Text>{/if}
      </div>
      {#if ended}
        <Button onclick={() => again(false)}>Play again</Button>
        <Button variant="outline" onclick={() => again(true)}>Watch it again</Button>
      {/if}
    </div>
  </div>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .board { display: grid; gap: 1.25rem 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr)); }
  .game { max-inline-size: 30rem; min-inline-size: 0; }
  .side { display: grid; gap: 1rem; align-content: start; grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .end { grid-column: 1 / -1; min-block-size: 3rem; }
</style>
