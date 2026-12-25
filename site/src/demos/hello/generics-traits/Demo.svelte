<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { Input } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm, still }: DemoProps = $props();
const program = new Program(() => wasm);
const kinds = [
  { value: 'numbers', label: 'Numbers' },
  { value: 'words', label: 'Words' },
  { value: 'cards', label: 'Cards' },
] as const;
type Kind = (typeof kinds)[number]['value'];
const lists: Record<Kind, string> = $state({
  numbers: '42 7 -3 19 100 8 0 23',
  words: 'mango kiwi pear 10 9 apple fig',
  cards: '9♠ 2♥ 9♣ 5♦ 2♣ 7♥',
});
let kind = $state<Kind>('numbers');
let step = $state(0);

const frames = $derived(program.text.split('\n'));
const at = $derived(Math.min(step, frames.length - 1));
const items = $derived((frames[at] ?? '').split(' '));
const before = $derived((frames[at - 1] ?? frames[at] ?? '').split(' '));

$effect(() => program.run(`${kind} ${lists[kind]}`));
$effect(() => {
  const last = frames.length - 1;
  if (still) {
    step = last;
    return;
  }
  step = 0;
  const timer = setInterval(() => {
    step += 1;
    if (step >= last) clearInterval(timer);
  }, 260);
  return () => clearInterval(timer);
});
$effect(() => () => program.close());
</script>

<div class="race">
  <Choices label="What to sort" options={kinds} bind:value={kind} />
  <Field label="The list" description="Separate the items with spaces.">
    {#snippet children(control)}
      <Input {...control.props} bind:value={lists[kind]} autocomplete="off" spellcheck={false} />
    {/snippet}
  </Field>
  <Outcome {program}>
    {#snippet children()}
      <ol aria-label="The list now">
        {#each items as item, i (i)}<li class={{ moved: item !== before[i] }}>{item}</li>{/each}
      </ol>
      <div class="row">
        <Button size="sm" variant="outline" disabled={at === 0} onclick={() => { step = at - 1; }}>Back</Button>
        <Button size="sm" variant="outline" disabled={at === frames.length - 1} onclick={() => { step = at + 1; }}>Forward</Button>
        <Text size="sm" tone="muted" tabular>Move {at} of {frames.length - 1}</Text>
      </div>
    {/snippet}
  </Outcome>
</div>

<style>
  .race { display: grid; gap: 1.5rem; }
  ol { list-style: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 0.5rem; }
  li { min-inline-size: 3rem; padding: 0.75rem; text-align: center; font-size: 1.125rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); }
  .moved { background: var(--tx-primary); color: var(--tx-primary-foreground); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 0.75rem; }
</style>
