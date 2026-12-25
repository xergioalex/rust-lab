<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const bugs = [
  { value: 'set', label: 'Forgets repeated numbers' },
  { value: 'almost', label: 'Stops one step early' },
  { value: 'text', label: 'Compares as words' },
  { value: 'good', label: 'No bug' },
] as const;
let bug = $state<(typeof bugs)[number]['value']>('almost');
let seed = $state(7);
$effect(() => program.run(`${bug} ${seed}`));
$effect(() => () => program.close());
</script>

<div class="hunt">
  <Text>The promise: sorting a list keeps its length and leaves it in order.</Text>
  <Choices label="Bug hidden in the sort" options={bugs} bind:value={bug} />
  <Dial label="Seed" bind:value={seed} min={1} max={50} />
  <Outcome {program}>
    {#snippet children(answer)}
      {const [tried, ...steps] = $derived(answer.split('\n'))}
      {#if steps.length === 0}
        <Text size="lg">{tried} random lists and not a single failure.</Text>
        <Text size="sm" tone="muted">That is good news, not a proof: list 1,001 could be the bad one.</Text>
      {:else}
        <Text>Random list number <strong>{tried}</strong> broke the promise. Then {steps.length - 1} simplifications:</Text>
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <ol tabindex="0" aria-label="Lists that still fail">
          {#each steps as step, i (i)}<li class={{ last: i === steps.length - 1 }}>{step}</li>{/each}
        </ol>
        <Text size="lg">The bug fits in <strong>{steps.at(-1)}</strong></Text>
      {/if}
    {/snippet}
  </Outcome>
</div>

<style>
  .hunt { display: grid; gap: 1.25rem; }
  ol { margin: 0; padding: 0.75rem 1rem 0.75rem 3rem; max-block-size: 16rem; overflow: auto; font-family: var(--tx-type-code-family); font-size: 0.8125rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); }
  .last { font-weight: 700; color: var(--tx-link); }
</style>
