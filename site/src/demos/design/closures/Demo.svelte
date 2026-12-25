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
  { value: 'fn', label: 'Fn: looks' },
  { value: 'fnmut', label: 'FnMut: changes' },
  { value: 'fnonce', label: 'FnOnce: gives away' },
] as const;
const about = {
  fn: { code: '|| format!("Hello, {name}")', luggage: 'a reference to the name', bag: '👀' },
  fnmut: { code: 'move || { visits += 1; … }', luggage: 'its own counter', bag: '🔢' },
  fnonce: { code: 'move || name', luggage: 'the whole name', bag: '💌' },
};
let kind = $state<(typeof kinds)[number]['value']>('fn');
let times = $state(3);
$effect(() => program.run(`${kind} ${kind === 'fnonce' ? 1 : times}`));
$effect(() => () => program.close());
</script>

<div class="trip">
  <Choices label="Kind of closure" options={kinds} bind:value={kind} />
  {#if kind === 'fnonce'}<Text>Calls: <strong>1</strong>. After that the letter is gone.</Text>
  {:else}<Dial label="Calls" bind:value={times} min={1} max={10} />{/if}
  <Text mono size="sm">{about[kind].code}</Text>
  <Outcome {program}>
    {#snippet children(answer)}
      {const [weight, ...said] = $derived(answer.split('\n'))}
      <div class="bag"><span aria-hidden="true">{about[kind].bag}</span><Text>Luggage: {about[kind].luggage}, <strong>{weight} bytes</strong></Text></div>
      <ol>{#each said as line, i (i)}<li>{line}</li>{/each}</ol>
    {/snippet}
  </Outcome>
</div>

<style>
  .trip { display: grid; gap: 1.25rem; }
  .bag { display: flex; align-items: center; gap: 0.75rem; }
  .bag span { font-size: 2.5rem; }
  ol { margin: 0; }
</style>
