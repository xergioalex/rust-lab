<script lang="ts">
import type { DemoProps } from '@kit/stage/types.ts';
import { Text } from 'texuli/typography';

let { recording }: DemoProps = $props();
const jobs = [
  {
    id: 'arithmetic',
    name: 'Pure arithmetic',
    about: 'The Collatz game for 1.5 million numbers. Each thread works with what it has in hand.',
  },
  {
    id: 'memory',
    name: 'A list of 512 MB',
    about: 'Combine 64 million numbers. The threads spend their time waiting for memory.',
  },
];
const rows = $derived(
  (recording?.steps[0]?.output ?? '').split('\n').map((line) => {
    const [job, ...numbers] = line.split(' ');
    const [threads = 1, median = 1, min = 1, max = 1] = numbers.map(Number);
    return { job, threads, median, min, max };
  }),
);
const panels = $derived(
  jobs.map((job) => {
    const own = rows.filter((row) => row.job === job.id);
    const base = own[0]?.median ?? 1;
    return { ...job, rows: own.map((row) => ({ ...row, speedup: base / row.median })) };
  }),
);
const width = (times: number) => `${(times / 8) * 100}%`;
</script>

<div class="scaling" data-state="done">
  {#each panels as { id, name, about, rows } (id)}
    <section aria-labelledby={`job-${id}`}>
      <Text id={`job-${id}`} weight="semibold">{name}</Text>
      <Text size="sm" tone="muted">{about}</Text>
      <table>
        <caption>Times faster than one thread. The thin mark is a perfect result.</caption>
        <thead><tr><th scope="col">Threads</th><th scope="col">Speed</th><th scope="col">Median</th></tr></thead>
        <tbody>
          {#each rows as { threads, speedup, median, min, max } (threads)}
            <tr>
              <th scope="row">{threads}</th>
              <td class="bars">
                <span class="track"><span class="bar" style:inline-size={width(speedup)}></span><i style:inset-inline-start={width(threads)}></i></span>
                {speedup.toFixed(1)}×
              </td>
              <td title={`From ${min} to ${max} ms`}>{median.toFixed(0)} ms</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
  {/each}
</div>

<style>
  .scaling { display: grid; gap: 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr)); }
  section { display: grid; gap: 0.5rem; align-content: start; }
  table { inline-size: 100%; border-collapse: collapse; font-size: 0.875rem; font-variant-numeric: tabular-nums; }
  caption { text-align: start; padding-block: 0.5rem; font-size: 0.8125rem; color: var(--tx-muted-foreground); }
  th, td { padding: 0.35rem 0.5rem 0.35rem 0; text-align: start; white-space: nowrap; }
  .bars { inline-size: 100%; }
  .track { position: relative; display: inline-block; vertical-align: middle; inline-size: calc(100% - 4rem); margin-inline-end: 0.5rem; block-size: 0.9rem; border-inline-start: 1px solid var(--tx-muted-foreground); }
  .bar { position: absolute; inset-block: 0; border-radius: 0 4px 4px 0; background: var(--tx-primary); }
  i { position: absolute; inset-block: -0.2rem; border-inline-start: 2px solid var(--tx-foreground); }
</style>
