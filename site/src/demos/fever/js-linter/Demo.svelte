<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import Problems from '@kit/stage/Problems.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Field } from 'texuli/field';
import { Textarea } from 'texuli/input';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
let source = $state(`const prices = { coffee: 3, arepa: 5, coffee: 4 };
let total = 0;
const discount = 0.1;

function pay(order, coupon) {
  for (const item of order) total += prices[item];
  if (coupon == 'friend') discount = 0.5;
  if (total === NaN) {}
  const receipt = 'thank you';
  debugger;
  return total * (1 - discount);
}

console.log(pay(['coffee', 'arepa']));`);
$effect(() => program.run(source));
const read = (output: string) =>
  output
    .split('\n')
    .filter(Boolean)
    .map((text) => {
      const [line = '1', column = '1', rule = '', message = ''] = text.split('\t');
      return { line: Number(line), column: Number(column), rule, message };
    });
$effect(() => () => program.close());
</script>

<div class="page">
  <div class="code"><Field label="JavaScript or TypeScript">{#snippet children(control)}<Textarea {...control.props} bind:value={source} rows={16} spellcheck={false} />{/snippet}</Field></div>
  <Outcome {program}>{#snippet children(output)}
    <div class="answer"><Problems {source} problems={read(output)} /></div>
  {/snippet}</Outcome>
</div>

<style>
  .page { display: grid; align-items: start; gap: 1.25rem; min-inline-size: 0; grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr)); } .code :global(textarea) { font-family: var(--tx-type-code-family); font-size: 0.8125rem; line-height: 1.6; white-space: pre; overflow-x: auto; }
  .answer { display: grid; gap: 1rem; min-inline-size: 0; }
</style>
