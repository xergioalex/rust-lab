<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Timeline from '@kit/stage/Timeline.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import { Text } from 'texuli/typography';

let { recording }: DemoProps = $props();
const NAMES = { bake: 'Baker', wait: 'Baker', decorate: 'Decorator', pack: 'Packer' } as const;
type Act = keyof typeof NAMES;
let chosen = $state('one');
const options = $derived(recording?.steps.map((s) => ({ value: s.id, label: s.title })) ?? []);
const step = $derived(recording?.steps.find((s) => s.id === chosen));
const events = $derived(
  (step?.output ?? '').split('\n').map((line) => {
    const [act = 'bake', cake, from, to] = line.split(' ');
    return { act: act as Act, cake: Number(cake), from: Number(from), to: Number(to) };
  }),
);
const rows = $derived(
  ['Baker', 'Decorator', 'Packer'].map((name) => ({
    name,
    spans: events
      .filter((e) => NAMES[e.act] === name && (e.act !== 'wait' || e.to > e.from))
      .map((e) => ({
        from: e.from,
        to: e.to,
        kind: e.act === 'wait' ? ('wait' as const) : ('work' as const),
        label: e.act === 'wait' ? `waits for a place for cake ${e.cake}` : `cake ${e.cake}`,
      })),
  })),
);
const waited = $derived(
  events.filter((e) => e.act === 'wait').reduce((sum, e) => sum + e.to - e.from, 0),
);
const end = $derived(Math.max(...events.map((e) => e.to)));
/** Cakes that were baked and not yet picked up by the decorator. */
const pile = $derived.by(() => {
  const starts = events.filter((e) => e.act === 'decorate').map((e) => e.from);
  const baked = events.filter((e) => e.act === 'bake').map((e) => e.to);
  return Math.max(
    ...baked.map((t) => baked.filter((b) => b <= t).length - starts.filter((s) => s < t).length),
  );
});
</script>

<div class="factory" data-state="done">
  <Choices label="Places on each belt" {options} bind:value={chosen} />
  <Text>Baking takes 10 ms, decorating 40 and packing 15. Stripes mean that the baker waits because the belt is full.</Text>
  <Timeline label={`Ten cakes in ${end} ms. The baker waited ${waited} ms.`} {rows} end={450} />
  <Text>Last cake out: <strong>{end} ms</strong>. The baker waited <strong>{waited} ms</strong>. Most cakes waiting at once: <strong>{pile}</strong>.</Text>
</div>

<style>
  .factory { display: grid; gap: 1.25rem; }
</style>
