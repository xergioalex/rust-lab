<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
let fizz = $state(3);
let buzz = $state(5);
$effect(() => program.run(`${fizz} ${buzz} 60`));
$effect(() => () => program.close());
</script>

<div class="game">
  <Dial label="Fizz: every" bind:value={fizz} min={0} max={12} />
  <Dial label="Buzz: every" bind:value={buzz} min={0} max={12} />
  <Outcome {program}>
    {#snippet children(text)}
      <ol>
        {#each text.split('\n') as word, i (i)}<li class={word.toLowerCase()}>{word}</li>{/each}
      </ol>
    {/snippet}
  </Outcome>
</div>

<style>
  .game { display: grid; gap: 1.5rem; }
  ol { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.4rem; grid-template-columns: repeat(auto-fill, minmax(5.25rem, 1fr)); }
  li { padding: 0.4rem 0.25rem; text-align: center; font-size: 0.875rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-sm); }
  .fizz { background: var(--tx-status-info-soft); color: var(--tx-status-info-soft-foreground); }
  .buzz { background: var(--tx-status-success-soft); color: var(--tx-status-success-soft-foreground); }
  .fizzbuzz { background: var(--tx-primary); color: var(--tx-primary-foreground); font-weight: 700; }
</style>
