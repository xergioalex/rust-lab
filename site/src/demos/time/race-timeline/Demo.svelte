<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Timeline from '@kit/stage/Timeline.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import { Text } from 'texuli/typography';

let { recording }: DemoProps = $props();
const about: Record<string, string> = {
  join: 'join! asks the three at the same time and waits for all of them. The total is the slowest one, not the sum.',
  select: 'select! keeps the first answer. The others are dropped at that very moment.',
  timeout: 'timeout is a race against a clock. Bogotá made it, but the group did not.',
};
let chosen = $state('join');
const options = $derived(recording?.steps.map((s) => ({ value: s.id, label: s.title })) ?? []);
const step = $derived(recording?.steps.find((s) => s.id === chosen));
const lines = $derived((step?.output ?? '').split('\n').map((line) => line.split(' ')));
const ending = $derived(lines.find(([word]) => word === 'end') ?? []);
const rows = $derived(
  ['bogota', 'madrid', 'tokyo'].map((name) => {
    const [, how, ms] = lines.find(([word]) => word === name) ?? [];
    return {
      name: { bogota: 'Bogotá', madrid: 'Madrid', tokyo: 'Tokyo' }[name] ?? name,
      spans: [
        {
          from: 0,
          to: Number(ms),
          kind: how === 'answered' ? ('work' as const) : ('stop' as const),
          label: how ?? '',
        },
      ],
    };
  }),
);
</script>

<div class="servers" data-state="done">
  <Choices label="How to wait" {options} bind:value={chosen} />
  <Text>{about[chosen]}</Text>
  <Timeline label={`Three requests, over after ${ending[1]} ms`} {rows} end={240} />
  <Text>After {ending[1]} ms: <strong>{ending.slice(2).join(' ')}</strong>. A dashed bar was cancelled.</Text>
</div>

<style>
  .servers { display: grid; gap: 1.25rem; }
</style>
