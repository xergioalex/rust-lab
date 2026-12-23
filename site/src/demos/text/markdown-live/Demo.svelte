<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Field } from 'texuli/field';
import { Textarea } from 'texuli/input';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
let text = $state(`# Arepas

Corn, water and **patience**. The [Rust book](https://doc.rust-lang.org/book/) does not say so.

- Mix
- Wait
- ~~Burn~~ Cook

| Filling | Stars |
|---|---|
| Cheese | 5 |
| Avocado | 4 |

And now an attack: <img src=x onerror="alert('hi')"> and [a prize](javascript:alert(1)).`);
$effect(() => program.run(text));
$effect(() => () => program.close());
</script>

<div class="page">
  <Field label="Markdown">{#snippet children(control)}<Textarea {...control.props} bind:value={text} rows={16} />{/snippet}</Field>
  <Outcome {program}>
    {#snippet children(html)}
      <!-- The module turns raw HTML into text and refuses unsafe links. Its tests hold the attacks. -->
      <div class="paper">{@html html}</div>
      <details><summary>See the HTML</summary><pre>{html}</pre></details>
    {/snippet}
  </Outcome>
</div>

<style>
  .page { display: grid; align-items: start; gap: 1.25rem; min-inline-size: 0; grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr)); }
  .paper { padding: 1rem 1.25rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); overflow: auto; }
  .paper :global(:first-child) { margin-block-start: 0; }
  .paper :global(:is(h2, h3, h4, h5, h6)) { font-family: inherit; line-height: 1.2; }
  .paper :global(table) { border-collapse: collapse; }
  .paper :global(:is(th, td)) { border: 1px solid var(--tx-border); padding: 0.3rem 0.75rem; text-align: start; }
  .paper :global(a) { color: var(--tx-link); }
  pre { overflow: auto; font-size: 0.8125rem; white-space: pre-wrap; }
  summary { cursor: pointer; }
</style>
