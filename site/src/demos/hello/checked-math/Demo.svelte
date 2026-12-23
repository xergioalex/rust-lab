<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const operators = [
  { value: '+', label: 'add' },
  { value: '-', label: 'subtract' },
  { value: '*', label: 'multiply' },
] as const;
let a = $state(200);
let b = $state(100);
let operator = $state<(typeof operators)[number]['value']>('+');
let plain = $state(false);

const exact = $derived(operator === '+' ? a + b : operator === '-' ? a - b : a * b);
const meanings: Record<string, string> = {
  checked: 'Tells you it does not fit',
  wrapping: 'Goes around, like a car odometer',
  saturating: 'Stays at the limit',
};
$effect(() => {
  // A new question goes back to the three safe answers.
  void [a, b, operator];
  plain = false;
});
$effect(() => program.run(`${a} ${operator} ${b}${plain ? ' plain' : ''}`));
$effect(() => () => program.close());
</script>

<div class="math">
  <Dial label="First number" bind:value={a} min={0} max={255} />
  <Choices label="Operation" options={operators} bind:value={operator} />
  <Dial label="Second number" bind:value={b} min={0} max={255} />
  <Text>On paper: <strong>{exact}</strong>. {exact >= 0 && exact <= 255 ? 'It fits in a u8.' : 'It does not fit in a u8, which holds 0 to 255.'}</Text>
  <Outcome {program}>
    {#snippet children(text)}
      {#if plain}
        <Text size="lg">The plain operator says <strong>{text}</strong></Text>
      {:else}
        <dl>
          {#each text.split('\n').map((line) => line.split(' ')) as [name = '', value] (name)}
            <div>
              <dt>{name}</dt>
              <dd class={{ none: value === 'none' }}>{value === 'none' ? 'None' : value}</dd>
              <dd class="meaning">{meanings[name]}</dd>
            </div>
          {/each}
        </dl>
      {/if}
    {/snippet}
  </Outcome>
  <div><Button variant="outline" onclick={() => { plain = !plain; }}>{plain ? 'Back to the three answers' : 'Use the plain operator'}</Button></div>
</div>

<style>
  .math { display: grid; gap: 1.25rem; }
  dl { display: grid; gap: 1rem; margin: 0; grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr)); }
  dl div { padding: 1rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); }
  dt { font-family: var(--tx-type-code-family); font-size: 0.875rem; }
  dd { margin: 0; font-size: 2rem; font-weight: 700; }
  .none { color: var(--tx-link); }
  .meaning { font-size: 0.875rem; font-weight: 400; color: var(--tx-muted-foreground); }
</style>
