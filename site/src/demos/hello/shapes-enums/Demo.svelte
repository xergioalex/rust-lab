<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const kinds = [
  { value: 'circle', label: 'Circle' },
  { value: 'rectangle', label: 'Rectangle' },
  { value: 'triangle', label: 'Triangle' },
] as const;
let kind = $state<(typeof kinds)[number]['value']>('triangle');
let width = $state(120);
let height = $state(90);

const variant = $derived(
  kind === 'circle'
    ? `Shape::Circle { radius: ${width / 2} }`
    : `Shape::${kind === 'rectangle' ? 'Rectangle { width' : 'Triangle { base'}: ${width}, height: ${height} }`,
);
$effect(() =>
  program.run(kind === 'circle' ? `circle ${width / 2}` : `${kind} ${width} ${height}`),
);
$effect(() => () => program.close());
</script>

<div class="shapes">
  <div class="controls">
    <Choices label="Shape" options={kinds} bind:value={kind} />
    <Dial label={kind === 'circle' ? 'Diameter' : kind === 'triangle' ? 'Base' : 'Width'} bind:value={width} min={20} max={180} step={2} />
    {#if kind !== 'circle'}<Dial label="Height" bind:value={height} min={20} max={180} step={2} />{/if}
    <Text mono size="sm">{variant}</Text>
  </div>
  <Outcome {program}>
    {#snippet children(text)}
      {const [area, path] = $derived(text.split('|'))}
      <svg viewBox="-100 -100 200 200" width="320" height="320" role="img" aria-label={`${kind} with an area of ${area}`}>
        <path d={path} />
      </svg>
      <Text align="center">Area: <strong>{area}</strong></Text>
    {/snippet}
  </Outcome>
</div>

<style>
  .shapes { display: grid; gap: 2rem; }
  .controls { display: grid; gap: 1.5rem; align-content: start; }
  svg { inline-size: min(100%, 20rem); block-size: auto; margin-inline: auto; }
  path { fill: var(--tx-primary); stroke: var(--tx-foreground); stroke-width: 2; }
  @media (min-width: 48rem) { .shapes { grid-template-columns: 1fr 1fr; } }
</style>
