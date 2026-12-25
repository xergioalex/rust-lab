<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Field } from 'texuli/field';
import { Input } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
let query = $state('gldg');
$effect(() => program.run(query));
interface Answer {
  searched: number;
  matching: number;
  best: { name: string; score: number; letters: number[] }[];
}
$effect(() => () => program.close());
</script>

<div class="page">
  <Field label="Find a package" description="The 10,000 names are invented.">
    {#snippet children(control)}<Input {...control.props} bind:value={query} autocomplete="off" spellcheck={false} />{/snippet}
  </Field>
  <Outcome {program}>
    {#snippet children(answer)}
      {const { searched, matching, best } = $derived(JSON.parse(answer) as Answer)}
      <Text><strong>{matching.toLocaleString('en')}</strong> of {searched.toLocaleString('en')} names</Text>
      {#if best.length === 0}<Text tone="muted">Nothing has those letters in that order.</Text>{/if}
      <ol>
        {#each best as { name, score, letters } (name)}
          <li><span>{#each name as letter, i (i)}{#if letters.includes(i)}<mark>{letter}</mark>{:else}{letter}{/if}{/each}</span><small>{score} points</small></li>
        {/each}
      </ol>
    {/snippet}
  </Outcome>
</div>

<style>
  .page { display: grid; gap: 1.25rem; }
  ol { list-style: none; margin: 0; padding: 0; min-block-size: 24rem; }
  li { display: flex; justify-content: space-between; align-items: baseline; gap: 1rem; padding: 0.4rem 0.75rem; border-block-end: 1px solid var(--tx-border); font-family: var(--tx-type-code-family); }
  mark { background: none; color: var(--tx-link); font-weight: 700; text-decoration: underline; text-underline-offset: 3px; }
  small { color: var(--tx-muted-foreground); }
</style>
