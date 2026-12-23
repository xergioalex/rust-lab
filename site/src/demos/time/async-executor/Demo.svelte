<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import Timeline from '@kit/stage/Timeline.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
let times = $state([3, 2, 4, 1]);
let step = $state(0);
const names = ['Pasta: water', 'Pasta: sauce', 'Rice: water', 'Rice: sauce'];
$effect(() => {
  program.run(times.join(' '));
  step = 0;
});
const events = $derived(
  program.text
    .split('\n')
    .filter(Boolean)
    .map((line) => {
      const [minute, who, ...what] = line.split(' ');
      return { minute: Number(minute), who: who ?? '', what: what.join(' ') };
    }),
);
const at = $derived(Math.min(step, events.length - 1));
const total = $derived(times.reduce((a, b) => a + b, 0));
const last = $derived(events.at(-1)?.minute ?? 0);
const rows = $derived(
  ['pasta', 'rice'].map((dish) => {
    const own = events.filter((e) => e.who === dish);
    return {
      name: dish === 'pasta' ? 'Pasta' : 'Rice',
      spans: own
        .slice(0, -1)
        .map((e, i) => ({
          from: e.minute,
          to: own[i + 1]?.minute ?? 0,
          kind: i % 2 ? ('work' as const) : ('wait' as const),
          label: e.what.replace('starts the ', ''),
        }))
        .filter((s) => s.to > s.from),
    };
  }),
);
$effect(() => () => program.close());
</script>

<div class="kitchen">
  <div class="dials">{#each names as name, i (name)}<Dial label={`${name}, minutes`} bind:value={times[i] as number} min={0} max={10} />{/each}</div>
  <Outcome {program}>
    {#snippet children()}
      <Timeline label={`Two dishes ready after ${last} minutes`} {rows} end={Math.max(last, 1)} unit="min" />
      <Text size="sm">Stripes: the water. Solid: the sauce.</Text>
      <Text>One cook, <strong>{last} minutes</strong>. One dish after the other: {total} minutes.</Text>
      <ol>
        {#each events as { minute, who, what }, i (i)}
          <li class={{ now: i === at, later: i > at }} aria-current={i === at ? 'step' : undefined}><b>{minute}</b> {who === 'cook' ? '🧑‍🍳 The cook' : who === 'pasta' ? '🍝 The pasta' : '🍚 The rice'} {what}</li>
        {/each}
      </ol>
      <div class="row">
        <Button size="sm" variant="outline" disabled={at <= 0} onclick={() => { step = at - 1; }}>Back</Button>
        <Button size="sm" disabled={at >= events.length - 1} onclick={() => { step = at + 1; }}>Next step</Button>
        <Text size="sm" tone="muted" tabular>Step {at + 1} of {events.length}</Text>
      </div>
    {/snippet}
  </Outcome>
</div>

<style>
  .kitchen { display: grid; gap: 1.25rem; }
  .dials { display: grid; gap: 0.75rem 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); }
  ol { list-style: none; margin: 0; padding: 0; columns: 19rem; font-size: 0.9375rem; }
  li { padding: 0.2rem 0.5rem; border-inline-start: 3px solid transparent; break-inside: avoid; }
  .now { border-color: var(--tx-primary); background: var(--tx-muted); font-weight: 600; }
  .later { color: var(--tx-muted-foreground); }
  b { display: inline-block; min-inline-size: 1.5rem; font-variant-numeric: tabular-nums; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 0.75rem; }
</style>
