<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Badge } from 'texuli/badge';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
let price = $state(20);
let discount = $state(150);
const money = (cents: string | undefined) =>
  (Number(cents) / 100).toLocaleString('en-US', { style: 'currency', currency: 'USD' });
$effect(() => program.run(`${price * 100} ${discount}`));
$effect(() => () => program.close());
</script>

<div class="shop">
  <Dial label="Price, in dollars" bind:value={price} min={-20} max={200} />
  <Dial label="Discount, in %" bind:value={discount} min={-50} max={200} />
  <Outcome {program}>
    {#snippet children(answer)}
      {const [careless, careful = ''] = $derived(answer.split('\n'))}
      {const good = $derived(careful.startsWith('ok '))}
      <div class="tills">
        <section aria-label="Plain numbers">
          <Text weight="semibold">Plain numbers</Text>
          <Text size="figure">{money(careless)}</Text>
          <Text size="sm" tone="muted">{Number(careless) < 0 ? 'The shop pays the customer.' : 'No complaints. Is it right?'}</Text>
        </section>
        <section aria-label="Types with a border">
          <Text weight="semibold">Types with a border</Text>
          {#if good}<Text size="figure">{money(careful.slice(3))}</Text>
          {:else}<div><Badge variant="destructive">Refused at the border</Badge></div>{/if}
          <Text size="sm" tone="muted">{good ? 'Both values were checked once.' : careful.replace('refused ', '')}</Text>
        </section>
      </div>
    {/snippet}
  </Outcome>
</div>

<style>
  .shop { display: grid; gap: 1.25rem; }
  .tills { display: grid; gap: 1rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); }
  section { display: grid; gap: 0.5rem; align-content: start; min-block-size: 9rem; padding: 1.25rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); }
</style>
