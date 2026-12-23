<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { Input } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const suggestions = ['Jose', 'José', '🦀', 'Zoë'];
let name = $state('José');

const hex = $derived(
  [...new TextEncoder().encode(name.trim())]
    .slice(0, 24)
    .map((b) => b.toString(16).padStart(2, '0')),
);

$effect(() => program.run(name));
$effect(() => () => program.close());
</script>

<div class="hello">
  <Field label="Your name">
    {#snippet children(control)}
      <Input {...control.props} bind:value={name} autocomplete="off" spellcheck={false} />
    {/snippet}
  </Field>
  <div class="row">
    {#each suggestions as suggestion (suggestion)}
      <Button size="sm" variant="secondary" onclick={() => { name = suggestion; }}>{suggestion}</Button>
    {/each}
    <Button size="sm" variant="outline" onclick={() => { name = 'a'.repeat(41); }}>A very long name</Button>
  </div>
  <div class="bytes">
    <Text size="sm" tone="muted">What crosses into Rust:</Text>
    <ol aria-label="Bytes of the name">
      {#each hex as byte, i (i)}<li class={{ wide: Number.parseInt(byte, 16) > 127 }}>{byte}</li>{/each}
    </ol>
  </div>
  <Outcome {program} size="figure" />
</div>

<style>
  .hello { display: grid; gap: 1.25rem; }
  .row, ol { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  .bytes { display: grid; gap: 0.5rem; min-block-size: 4rem; }
  ol { list-style: none; margin: 0; padding: 0; font-family: var(--tx-type-code-family); }
  li { padding: 0.15rem 0.5rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-sm); }
  .wide { background: var(--tx-primary); color: var(--tx-primary-foreground); border-color: var(--tx-primary); }
</style>
