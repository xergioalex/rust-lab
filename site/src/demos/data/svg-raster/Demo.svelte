<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { Textarea } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const wrap = (body: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 140">\n${body}\n</svg>`;
const examples = [
  {
    label: 'Beach',
    svg: wrap(`  <defs>
    <linearGradient id="sky" x2="0" y2="1">
      <stop stop-color="#fb923c"/><stop offset="1" stop-color="#fde68a"/>
    </linearGradient>
    <filter id="soft"><feGaussianBlur stdDeviation="3"/></filter>
  </defs>
  <rect width="200" height="140" fill="url(#sky)"/>
  <circle cx="140" cy="62" r="26" fill="#fff" filter="url(#soft)" opacity=".7"/>
  <circle cx="140" cy="62" r="18" fill="#fef3c7"/>
  <path d="M0 95 q25 -14 50 0 t50 0 t50 0 t50 0 v45 h-200z" fill="#0f766e"/>
  <path d="M0 112 q25 -10 50 0 t50 0 t50 0 t50 0 v28 h-200z" fill="#134e4a"/>
  <g transform="translate(62 104)" stroke="#431407" stroke-width="2">
    <path d="M-18 0 h36 l-7 11 h-22z" fill="#c2410c"/>
    <path d="M0 0 v-34 l16 26 h-16" fill="#fff7ed" stroke-linejoin="round"/>
  </g>`),
  },
  {
    label: 'Pattern',
    svg: wrap(`  <defs>
    <pattern id="p" width="20" height="20" patternUnits="userSpaceOnUse" patternTransform="rotate(30)">
      <rect width="20" height="20" fill="#1e293b"/><circle cx="10" cy="10" r="6" fill="#f97316"/>
    </pattern>
    <clipPath id="c"><path d="M100 10 L125 60 180 65 138 98 150 135 100 112 50 135 62 98 20 65 75 60z"/></clipPath>
  </defs>
  <rect width="200" height="140" fill="url(#p)" clip-path="url(#c)"/>`),
  },
  {
    label: 'With letters',
    svg: wrap(`  <rect width="200" height="140" fill="#fde68a"/>
  <circle cx="100" cy="50" r="24" fill="#c2410c"/>
  <text x="100" y="115" font-size="28" text-anchor="middle">letters</text>`),
  },
  {
    label: 'Not closed',
    svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9">\n  <circle r="5">',
  },
];
let svg = $state(examples[0]?.svg ?? '');
let width = $state(480);
let canvas = $state<HTMLCanvasElement>();
let browser = $state('');
let different = $state<number | undefined>();
$effect(() => program.run(`${width}\n${svg}`));

const numbers = (bytes: Uint8Array, count: number) =>
  new Uint32Array(bytes.slice(0, count * 4).buffer);
const answer = $derived.by(() => {
  const { output } = program;
  if (!output) return;
  const [status] = numbers(output, 1);
  if (status) return { error: new TextDecoder().decode(output.subarray(4)) };
  const [, w = 1, h = 1] = numbers(output, 3);
  return { picture: new ImageData(new Uint8ClampedArray(output.slice(12).buffer), w, h) };
});

$effect(() => {
  const url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
  browser = url;
  return () => URL.revokeObjectURL(url);
});

/** Paints the same drawing with the browser and counts the pixels that disagree. */
$effect(() => {
  const picture = answer?.picture;
  if (!picture || !canvas) return;
  canvas.width = picture.width;
  canvas.height = picture.height;
  canvas.getContext('2d')?.putImageData(picture, 0, 0);
  const other = new Image();
  let current = true;
  different = undefined;
  other.onload = () => {
    const context = new OffscreenCanvas(picture.width, picture.height).getContext('2d');
    if (!current || !context) return;
    context.drawImage(other, 0, 0, picture.width, picture.height);
    const { data } = context.getImageData(0, 0, picture.width, picture.height);
    let count = 0;
    for (let i = 0; i < data.length; i += 4) {
      if ([0, 1, 2, 3].some((c) => Math.abs((data[i + c] ?? 0) - (picture.data[i + c] ?? 0)) > 24))
        count += 1;
    }
    different = (count * 400) / data.length;
  };
  // Firefox does not know how large a drawing without a size is, so the copy to compare gets one.
  const sized = /<svg[^>]*\swidth=/.test(svg)
    ? svg
    : svg.replace('<svg', `<svg width="${picture.width}" height="${picture.height}"`);
  const copy = URL.createObjectURL(new Blob([sized], { type: 'image/svg+xml' }));
  other.src = copy;
  return () => {
    current = false;
    URL.revokeObjectURL(copy);
  };
});
$effect(() => () => program.close());
</script>

<div class="page">
  <div class="row">{#each examples as example (example.label)}<Button size="sm" variant="secondary" onclick={() => { svg = example.svg; }}>{example.label}</Button>{/each}</div>
  <Outcome {program}>
    {#snippet children()}
      {#if answer?.error}<Text>{answer.error}</Text>
      {:else}
        <div class="pair">
          <figure><canvas bind:this={canvas} width="480" height="336" aria-label="The drawing, painted by Rust"></canvas><figcaption>Rust, in WebAssembly</figcaption></figure>
          <figure><img src={browser} width="480" height="336" alt="The same drawing, painted by your browser" /><figcaption>Your browser</figcaption></figure>
        </div>
        <Text>{#if different === undefined}Comparing…{:else}<strong>{different.toFixed(2)}%</strong> of the pixels are clearly different.{/if}</Text>
      {/if}
    {/snippet}
  </Outcome>
  <Dial label="Width in pixels" bind:value={width} min={16} max={1000} step={8} />
  <Field label="The drawing">{#snippet children(control)}<Textarea {...control.props} bind:value={svg} rows={12} spellcheck={false} />{/snippet}</Field>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .row { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  .pair { display: grid; gap: 1rem; align-items: start; grid-template-columns: repeat(auto-fit, minmax(min(100%, 17rem), 1fr)); }
  figure { margin: 0; }
  figcaption { font-size: 0.8125rem; color: var(--tx-muted-foreground); }
  canvas, img { display: block; inline-size: 100%; block-size: auto; border-radius: var(--tx-shape-radius-md); image-rendering: pixelated; }
</style>
