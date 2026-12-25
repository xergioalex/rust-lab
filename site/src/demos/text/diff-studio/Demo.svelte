<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { Textarea } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const example = {
  before:
    'Arepas for four\n\n2 cups of corn flour\n1 cup of water\nSalt\n\nMix and wait 5 minutes.\nCook on a hot plate.\n',
  after:
    'Arepas for four\n\n2 cups of corn flour\n2 cups of warm water\nSalt\nCheese\n\nMix and wait 10 minutes.\nCook on a hot plate.\n',
};
let before = $state(example.before);
let after = $state(example.after);
$effect(() => program.run(`${before}\u001e${after}`));
interface Report {
  similarity: number;
  lines: { sign: string; parts: [boolean, string][] }[];
  patch: string;
}
const NAMES: Record<string, string> = { '+': 'added: ', '-': 'removed: ', ' ': '' };
$effect(() => () => program.close());
</script>

<div class="page">
  <div class="texts">
    <Field label="Before">{#snippet children(control)}<Textarea {...control.props} bind:value={before} rows={9} />{/snippet}</Field>
    <Field label="After">{#snippet children(control)}<Textarea {...control.props} bind:value={after} rows={9} />{/snippet}</Field>
  </div>
  <div><Button size="sm" variant="secondary" onclick={() => { [before, after] = [after, before]; }}>Swap them</Button></div>
  <Outcome {program}>
    {#snippet children(answer)}
      {const report = $derived(JSON.parse(answer) as Report)}
      <Text><strong>{Math.round(report.similarity * 100)}%</strong> alike</Text>
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div class="diff" tabindex="0" role="region" aria-label="Differences">
        {#each report.lines as { sign, parts }, i (i)}
          <div class={{ added: sign === '+', removed: sign === '-' }}><span aria-hidden="true">{sign}</span><span class="tx-visually-hidden">{NAMES[sign]}</span>{#each parts as [changed, text], j (j)}{#if changed}<strong>{text}</strong>{:else}{text}{/if}{/each}</div>
        {/each}
      </div>
      <details><summary>See it as a patch</summary><pre>{report.patch || 'The texts are equal: the patch is empty.'}</pre></details>
    {/snippet}
  </Outcome>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .texts { display: grid; align-items: start; gap: 1rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 18rem), 1fr)); }
  .diff { overflow: auto; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); font-family: var(--tx-type-code-family); font-size: 0.8125rem; }
  .diff > div { padding: 0.15rem 0.75rem; white-space: pre-wrap; min-block-size: 1.5rem; }
  .diff span:first-child { display: inline-block; inline-size: 1.5rem; }
  .tx-visually-hidden { position: absolute; inline-size: 1px; block-size: 1px; overflow: hidden; clip-path: inset(50%); }
  .added { background: var(--tx-status-success-soft); color: var(--tx-status-success-soft-foreground); }
  .removed { background: var(--tx-status-danger-soft); color: var(--tx-status-danger-soft-foreground); }
  .diff strong { text-decoration: underline; text-underline-offset: 3px; }
  pre { overflow: auto; font-size: 0.8125rem; }
  summary { cursor: pointer; }
</style>
