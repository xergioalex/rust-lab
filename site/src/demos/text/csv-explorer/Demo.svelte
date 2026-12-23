<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Badge } from 'texuli/badge';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { FileUpload } from 'texuli/file-upload';
import { Input } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const small = `city,country,people,note
Pereira,Colombia,480000,home of this lab
"Ciudad Real, vieja",Spain,75000,a comma inside the name
Tokyo,Japan,14000000,"the ""eastern capital"" today"
Oslo,Norway,,nobody counted
Quito,Ecuador,1800000,
Lagos,Nigeria,15000000,`;
const broken = 'city,country,people\nPereira,Colombia,480000\nTokyo,14000000\nOslo,Norway,700000';
/** Invented measurements, always the same ones. */
function large(): string {
  const cities = ['Pereira', 'Tokyo', 'Oslo', 'Lagos', 'Quito', 'Lima', 'Cairo'];
  const rows = ['id,city,temperature,humidity'];
  for (let i = 1; i <= 200_000; i++) {
    const wave = (i * 7919) % 1000;
    rows.push(`${i},${cities[wave % 7]},${(wave / 25 - 5).toFixed(1)},${(i * 31) % 101}`);
  }
  return rows.join('\n');
}
let file = $state.raw(small);
let order = $state(0);
let filter = $state('');
const open = (text: string) => {
  file = text;
  order = 0;
  filter = '';
};
$effect(() => program.run(`${order}\t${filter}\n${file}`));

interface Column {
  name: string;
  kind: string;
  empty: number;
  min: number | null;
  max: number | null;
  mean: number | null;
}
interface Report {
  rows: number;
  matching: number;
  columns: Column[];
  preview: string[][];
}
const number = (value: number) => value.toLocaleString('en', { maximumFractionDigits: 2 });
const sort = (column: number) => {
  order = order === column ? -column : column;
};
$effect(() => () => program.close());
</script>

<div class="page">
  <div class="row">
    <Button size="sm" variant="secondary" onclick={() => open(small)}>Small file</Button>
    <Button size="sm" variant="secondary" onclick={() => open(large())}>200,000 rows</Button>
    <Button size="sm" variant="secondary" onclick={() => open(broken)}>Broken file</Button>
  </div>
  <Field label="Or a file of yours" description="Up to 30 MB. It is read here and never leaves this page.">
    {#snippet children(control)}
      <FileUpload {...control.props} variant="compact" labels={{ description: "Drop a file here or choose one.", empty: "" }} accept=".csv,text/csv,text/plain" multiple={false} maxSize={30 * 1024 * 1024} onFilesAdd={async ([first]) => { if (first) open(await first.text()); }} />
    {/snippet}
  </Field>
  <Field label="Keep the rows with">
    {#snippet children(control)}<Input {...control.props} bind:value={filter} autocomplete="off" />{/snippet}
  </Field>
  <Outcome {program}>
    {#snippet children(answer)}
      {#if answer.startsWith('error ')}
        <div><Badge variant="destructive">Broken file</Badge></div>
        <Text>{answer.slice(6)}</Text>
      {:else}
        {const report = $derived(JSON.parse(answer) as Report)}
        <Text><strong>{number(report.matching)}</strong> of {number(report.rows)} rows. Press a title to sort.</Text>
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <div class="scroll" tabindex="0" role="region" aria-label="First rows of the file">
          <table>
            <thead>
              <tr>
                {#each report.columns as { name, kind, empty, min, max, mean }, i (i)}
                  <th scope="col" aria-sort={order === i + 1 ? 'ascending' : order === -i - 1 ? 'descending' : 'none'}>
                    <Button size="sm" variant="ghost" onclick={() => sort(i + 1)}>{name} {order === i + 1 ? '↑' : order === -i - 1 ? '↓' : ''}</Button>
                    <small>{kind}{empty ? `, ${number(empty)} empty` : ''}</small>
                    {#if min !== null && max !== null && mean !== null}<small>{number(min)} to {number(max)}, mean {number(mean)}</small>{/if}
                  </th>
                {/each}
              </tr>
            </thead>
            <tbody>{#each report.preview as cells, i (i)}<tr>{#each cells as cell, j (j)}<td>{cell}</td>{/each}</tr>{/each}</tbody>
          </table>
        </div>
      {/if}
    {/snippet}
  </Outcome>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .row { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  .scroll { overflow: auto; max-block-size: 26rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); }
  table { border-collapse: collapse; inline-size: 100%; font-size: 0.875rem; font-variant-numeric: tabular-nums; }
  th, td { padding: 0.4rem 0.75rem; text-align: start; vertical-align: top; white-space: nowrap; border-block-end: 1px solid var(--tx-border); }
  small { display: block; padding-inline: 0.5rem; font-weight: 400; color: var(--tx-muted-foreground); }
</style>
