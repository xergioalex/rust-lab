<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Badge } from 'texuli/badge';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { Textarea } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const examples = [
  { label: 'Good', text: 'port = 8080\nworkers = 4' },
  { label: 'Not a number', text: 'port = many\nworkers = 4' },
  { label: 'Too large', text: 'port = 70000\nworkers = 4' },
  { label: 'Unknown key', text: 'port = 8080\ncolor = red' },
  { label: 'No equals', text: 'port 8080\nworkers = 4' },
  { label: 'Missing', text: 'port = 8080' },
];
let text = $state(examples[0]?.text ?? '');
$effect(() => program.run(text));
$effect(() => () => program.close());
</script>

<div class="config">
  <Field label="Settings of the server">
    {#snippet children(control)}<Textarea {...control.props} bind:value={text} rows={4} spellcheck={false} />{/snippet}
  </Field>
  <div class="row">
    {#each examples as example (example.label)}<Button size="sm" variant="secondary" onclick={() => { text = example.text; }}>{example.label}</Button>{/each}
  </div>
  <Outcome {program}>
    {#snippet children(answer)}
      {const [state, message, value, cause] = $derived(answer.split('\n'))}
      <div><Badge variant={state === 'ok' ? 'success' : 'destructive'}>{state === 'ok' ? 'Ok' : 'Err'}</Badge></div>
      <Text size="lg">{message}</Text>
      <Text size="sm" tone="muted">For people, above. For the program:</Text>
      <Text mono size="sm">{value}</Text>
      {#if cause}<Text size="sm">Caused by: <strong>{cause}</strong></Text>{/if}
    {/snippet}
  </Outcome>
</div>

<style>
  .config { display: grid; gap: 1.25rem; }
  .row { display: flex; flex-wrap: wrap; gap: 0.5rem; }
</style>
