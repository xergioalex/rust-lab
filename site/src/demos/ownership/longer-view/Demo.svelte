<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Field } from 'texuli/field';
import { Input } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
let left = $state('a short story');
let right = $state('a slightly longer story');
const input = $derived(`${left}\n${right}`);
const bytes = $derived(new TextEncoder().encode(input));
$effect(() => program.run(input));
const read = (from: number, to: number) => new TextDecoder().decode(bytes.slice(from, to));
$effect(() => () => program.close());
</script>

<div class="view">
  <Field label="Left">{#snippet children(control)}<Input {...control.props} bind:value={left} maxlength={60} autocomplete="off" />{/snippet}</Field>
  <Field label="Right">{#snippet children(control)}<Input {...control.props} bind:value={right} maxlength={60} autocomplete="off" />{/snippet}</Field>
  <Outcome {program}>
    {#snippet children(text)}
      {const [start = 0, length = 0] = $derived(text.split(' ').map(Number))}
      <Text size="sm" tone="muted">Both texts, side by side in memory. The answer is the part in color:</Text>
      <p class="memory">{read(0, start).replace('\n', ' ⏎ ')}<mark>{read(start, start + length)}</mark>{read(start + length, bytes.length).replace('\n', ' ⏎ ')}</p>
      <Text>Rust returned a start (<strong>{start}</strong>) and a length (<strong>{length}</strong> bytes). Letters copied: <strong>0</strong>.</Text>
    {/snippet}
  </Outcome>
</div>

<style>
  .view { display: grid; gap: 1.25rem; }
  .memory { margin: 0; padding: 1rem; font-family: var(--tx-type-code-family); line-height: 1.8; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); white-space: pre-wrap; }
  mark { padding: 0.15em 0.1em; background: var(--tx-primary); color: var(--tx-primary-foreground); }
</style>
