<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Alert } from 'texuli/alert';
import { Switch } from 'texuli/choice';
import { Field } from 'texuli/field';
import { Textarea } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const years = [
  { value: '2025', label: '2025' },
  { value: '2022', label: '2022' },
  { value: '2019', label: '2019' },
  { value: '2017', label: '2017' },
];
let year = $state('2019');
let small = $state(false);
let source = $state(`.card {
  --accent: oklch(65% 0.2 40);
  color: color-mix(in oklch, #c2410c 70%, white);
  background: rgb(0 0 0 / 5%);
  inset: 0;
  margin-inline: 1rem;

  &:hover {
    color: lch(50% 60 40);
  }

  @media (width >= 40rem) {
    display: flex;
  }
}`);
const bytes = (text: string) => new TextEncoder().encode(text).length;
$effect(() => program.run(`${year} ${small ? 'small' : 'pretty'}\n${source}`));
$effect(() => () => program.close());
</script>

<div class="top">
  <Choices label="For the browsers of" bind:value={year} options={years} />
  <Switch bind:checked={small} label="As small as possible" />
</div>
<div class="page">
  <div class="code"><Field label="Your CSS">{#snippet children(control)}<Textarea {...control.props} bind:value={source} rows={18} spellcheck={false} />{/snippet}</Field></div>
  <Outcome {program}>{#snippet children(output)}
    {const css = $derived(output.slice(3))}
    <div class="answer">
      {#if output.startsWith('no')}
        {const [line, column, reason] = $derived(css.split('\t'))}
        <Alert tone="warning" title={`Line ${line}, column ${column}`}>{reason}</Alert>
      {:else}
        <Text weight="medium">For the browsers of {year}</Text>
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <pre tabindex="0" aria-label="Compiled CSS">{css}</pre>
        <Text size="sm" tone="muted" tabular>From {bytes(source)} to {bytes(css)} bytes.</Text>
      {/if}
    </div>
  {/snippet}</Outcome>
</div>

<style>
  .top { display: flex; flex-wrap: wrap; align-items: center; gap: 0.75rem 2rem; margin-block-end: 1.25rem; }
  .page { display: grid; align-items: start; gap: 1.25rem; min-inline-size: 0; grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr)); } .code :global(textarea) { font-family: var(--tx-type-code-family); font-size: 0.8125rem; line-height: 1.6; white-space: pre; overflow-x: auto; }
  .answer { display: grid; gap: 0.75rem; min-inline-size: 0; }
  pre { margin: 0; padding: 1rem; overflow: auto; max-block-size: 30rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); background: var(--tx-muted); font-family: var(--tx-type-code-family); font-size: 0.8125rem; line-height: 1.6; white-space: pre-wrap; overflow-wrap: anywhere; }
</style>
