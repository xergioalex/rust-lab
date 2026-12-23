<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Badge } from 'texuli/badge';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { Input } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const examples = [
  '3 apples at 2.50',
  '1 cake at 18 # no nuts',
  'three apples at 2',
  '3 apples',
  '3 apples at free',
];
let order = $state(examples[0] ?? '');
$effect(() => program.run(order));
$effect(() => () => program.close());
</script>

<div class="order">
  <Field label="Your order" description="Quantity, product, price and, if you want, a note after #.">
    {#snippet children(control)}
      <Input {...control.props} bind:value={order} autocomplete="off" spellcheck={false} />
    {/snippet}
  </Field>
  <div class="row">
    {#each examples as example (example)}
      <Button size="sm" variant="secondary" onclick={() => { order = example; }}>{example}</Button>
    {/each}
  </div>
  <Outcome {program}>
    {#snippet children(text)}
      {const [state, first, second, third] = $derived(text.split('\n'))}
      {#if state === 'ok'}
        <div><Badge variant="success">Ok(Order)</Badge></div>
        <Text size="lg">{first}, total <strong>{second}</strong></Text>
        <Text mono size="sm">note: {third === 'none' ? 'None' : `Some("${third}")`}</Text>
      {:else}
        <div><Badge variant="destructive">Err(Problem)</Badge></div>
        <Text size="lg">{first}</Text>
        <Text mono size="sm">Problem::{second}</Text>
      {/if}
    {/snippet}
  </Outcome>
</div>

<style>
  .order { display: grid; gap: 1.25rem; }
  .row { display: flex; flex-wrap: wrap; gap: 0.5rem; }
</style>
