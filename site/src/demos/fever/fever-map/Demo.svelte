<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Field } from 'texuli/field';
import { Input } from 'texuli/input';
import { Timeline } from 'texuli/timeline';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const themes = [
  { value: 'origin,safety,systems,tools,machines,doubts', label: 'Everything' },
  { value: 'origin', label: 'Origin' },
  { value: 'safety', label: 'Safety' },
  { value: 'systems', label: 'Systems' },
  { value: 'tools', label: 'Tools' },
  { value: 'machines', label: 'Machines' },
  { value: 'doubts', label: 'Doubts' },
];
const MONTHS = [
  '',
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];
let theme = $state(themes[0]?.value ?? '');
let from = $state(2006);
let text = $state('');
$effect(() => program.run(`${theme}\n${from} 2026\n${text}`));

const read = (output: string) =>
  output
    .split('\n')
    .filter(Boolean)
    .map((line, i) => {
      const [year = '', month = '0', , title = '', description = '', href = ''] = line.split('\t');
      const doubt = line.includes('\tdoubts\t');
      return {
        id: `${i}-${title}`,
        year: Number(year),
        time: `${MONTHS[Number(month)]} ${year}`.trim(),
        title,
        description,
        href,
        tone: doubt ? ('warning' as const) : ('info' as const),
      };
    });
const YEARS = Array.from({ length: 21 }, (_, i) => 2006 + i);
$effect(() => () => program.close());
</script>

<div class="page">
  <Choices label="Theme" bind:value={theme} options={themes} />
  <div class="row">
    <Dial label="From the year" bind:value={from} min={2006} max={2026} plain />
    <Field label="Search">{#snippet children(control)}<Input {...control.props} bind:value={text} placeholder="elevator, Go, 2025…" />{/snippet}</Field>
  </div>
  <Outcome {program}>
    {#snippet children(output)}
      {const events = $derived(read(output))}
      {const most = $derived(Math.max(1, ...YEARS.map((year) => events.filter((event) => event.year === year).length)))}
      <div class="page">
        <figure>
          <div class="bars" aria-hidden="true">
            {#each YEARS as year (year)}<span style:block-size={`${(events.filter((event) => event.year === year).length / most) * 100}%`}></span>{/each}
          </div>
          <div class="ends" aria-hidden="true"><Text as="span" size="xs" tone="muted">2006</Text><Text as="span" size="xs" tone="muted">2026</Text></div>
          <figcaption><Text size="sm" tone="muted">{events.length} of the moments that we chose, by year. It is our selection, not a measure of the world.</Text></figcaption>
        </figure>
        {#if events.length > 0}<Timeline items={events} label="Moments of Rust" />{:else}<Text>Nothing with that. Try a shorter word.</Text>{/if}
      </div>
    {/snippet}
  </Outcome>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .row { display: grid; gap: 1rem 2rem; align-items: end; grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr)); }
  figure { margin: 0; display: grid; gap: 0.25rem; }
  .bars { display: flex; align-items: flex-end; gap: 2px; block-size: 6rem; border-block-end: 1px solid var(--tx-border); }
  .bars span { flex: 1; background: var(--tx-primary); border-radius: var(--tx-shape-radius-sm) var(--tx-shape-radius-sm) 0 0; }
  .ends { display: flex; justify-content: space-between; }
</style>
