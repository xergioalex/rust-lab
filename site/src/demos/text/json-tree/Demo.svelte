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
const good = `{
  "name": "Arepa",
  "servings": 4,
  "difficulty": "easy",
  "ingredients": [
    { "name": "corn flour", "grams": 250 },
    { "name": "cheese", "grams": 80, "optional": true }
  ]
}`;
const examples = [
  { label: 'Good', text: good },
  { label: 'Too many servings', text: good.replace('4', '400') },
  { label: 'A new difficulty', text: good.replace('easy', 'deadly') },
  { label: 'A typo', text: good.replace('servings', 'servngs') },
  { label: 'A comma too many', text: good.replace('true }', 'true },') },
];
let text = $state(good);
$effect(() => program.run(text));
interface Answer {
  value?: string;
  error?: { line: number; column: number; message: string };
}
$effect(() => () => program.close());
</script>

<div class="page">
  <div class="row">{#each examples as example (example.label)}<Button size="sm" variant="secondary" onclick={() => { text = example.text; }}>{example.label}</Button>{/each}</div>
  <div class="sides">
    <Field label="Recipe, in JSON">{#snippet children(control)}<Textarea {...control.props} bind:value={text} rows={13} spellcheck={false} />{/snippet}</Field>
    <Outcome {program}>
      {#snippet children(answer)}
        {const { value, error } = $derived(JSON.parse(answer) as Answer)}
        {#if error}
          <div><Badge variant="destructive">Not a recipe</Badge></div>
          <Text>{error.message}</Text>
          {const line = $derived(text.split('\n')[error.line - 1] ?? '')}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <pre tabindex="0" role="region" aria-label="The guilty line">{line}{'\n'}{' '.repeat(Math.max(error.column - 1, 0))}^</pre>
        {:else}
          <div><Badge variant="success">A Recipe</Badge></div>
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <pre tabindex="0" role="region" aria-label="The value in Rust">{value}</pre>
        {/if}
      {/snippet}
    </Outcome>
  </div>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .row { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  .sides { display: grid; align-items: start; gap: 1.25rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr)); }
  pre { margin: 0; overflow: auto; font-size: 0.8125rem; }
</style>
