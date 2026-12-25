<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Switch } from 'texuli/choice';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const travelers = [
  { bit: 1, icon: '🧑‍🌾', name: 'farmer' },
  { bit: 2, icon: '🐺', name: 'wolf' },
  { bit: 4, icon: '🐐', name: 'goat' },
  { bit: 8, icon: '🥬', name: 'cabbage' },
];
let seats = $state(1);
let wolfGoat = $state(true);
let goatCabbage = $state(true);
let wolfCabbage = $state(false);
let step = $state(0);
const input = $derived(
  [seats, wolfGoat && 'wg', goatCabbage && 'gc', wolfCabbage && 'wc'].filter(Boolean).join(' '),
);
$effect(() => {
  step = 0;
  program.run(input);
});
const on = (side: number) => travelers.filter(({ bit }) => side & bit);
const names = (side: number) =>
  on(side)
    .map((t) => t.name)
    .join(', ') || 'nobody';
$effect(() => () => program.close());
</script>

<div class="river">
  <Dial label="Seats besides the farmer" bind:value={seats} min={1} max={3} />
  <div class="rules">
    <Switch bind:checked={wolfGoat} label="The wolf eats the goat" />
    <Switch bind:checked={goatCabbage} label="The goat eats the cabbage" />
    <Switch bind:checked={wolfCabbage} label="The wolf eats the cabbage" />
  </div>
  <Outcome {program}>
    {#snippet children(answer)}
      {const [seen, path = ''] = $derived(answer.split('\n'))}
      {#if path === 'impossible'}
        <Text size="lg">Impossible. Every situation it can reach was visited ({seen}), and none is the far side.</Text>
      {:else}
        {const states = $derived(path.split(' ').map(Number))}
        {const at = $derived(Math.min(step, states.length - 1))}
        {const far = $derived(states[at] ?? 0)}
        <div class="banks">
          <div role="img" aria-label={`Near side: ${names(15 & ~far)}`}>{#each on(15 & ~far) as { icon } (icon)}<span>{icon}</span>{/each}</div>
          <div class="water" aria-hidden="true">🛶</div>
          <div role="img" aria-label={`Far side: ${names(far)}`}>{#each on(far) as { icon } (icon)}<span>{icon}</span>{/each}</div>
        </div>
        <div class="row">
          <Button size="sm" variant="outline" disabled={at === 0} onclick={() => { step = at - 1; }}>Back</Button>
          <Button size="sm" disabled={at === states.length - 1} onclick={() => { step = at + 1; }}>Cross the river</Button>
          <Text size="sm" tone="muted" tabular>Crossing {at} of {states.length - 1}</Text>
        </div>
        <Text>Shortest way: <strong>{states.length - 1} crossings</strong>. Situations visited: {seen}.</Text>
      {/if}
    {/snippet}
  </Outcome>
</div>

<style>
  .river { display: grid; gap: 1.25rem; }
  .rules { display: grid; gap: 0.75rem; }
  .banks { display: grid; grid-template-columns: 1fr auto 1fr; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-lg); overflow: hidden; }
  .banks > div { display: flex; flex-wrap: wrap; align-content: center; justify-content: center; gap: 0.25rem; min-block-size: 9rem; padding: 0.5rem; font-size: clamp(1.75rem, 6vw, 2.75rem); }
  .water { background: var(--tx-status-info-soft); min-inline-size: 4rem; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 0.75rem; }
  .rules { max-inline-size: 28rem; }
</style>
