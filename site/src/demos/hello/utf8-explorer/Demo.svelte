<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { Input } from 'texuli/input';
import { Stat } from 'texuli/stat';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const examples = ['El año del ñandú', '👨‍👩‍👧 🇨🇴', 'e\u0301 = é', 'नमस्ते'];
let text = $state(examples[0] ?? '');
$effect(() => program.run(text));

const parse = (answer: string) =>
  answer
    .split('\n')
    .filter(Boolean)
    .map((line) => {
      const [symbol = '', chars = ''] = line.split('\t');
      return {
        symbol: symbol.replace(/\\u\{([0-9a-f]+)\}/g, (_, code) =>
          String.fromCodePoint(Number.parseInt(code, 16)),
        ),
        chars: chars.split(' ').map((char) => {
          const [point = '', bytes = ''] = char.split(':');
          return { point, bytes: bytes.split('-') };
        }),
      };
    });
$effect(() => () => program.close());
</script>

<div class="explorer">
  <Field label="Any text">
    {#snippet children(control)}
      <Input {...control.props} bind:value={text} maxlength={80} autocomplete="off" spellcheck={false} />
    {/snippet}
  </Field>
  <div class="row">
    {#each examples as example (example)}
      <Button size="sm" variant="secondary" onclick={() => { text = example; }}>{example}</Button>
    {/each}
  </div>
  <Outcome {program}>
    {#snippet children(answer)}
      {const symbols = $derived(parse(answer))}
      {const chars = $derived(symbols.flatMap((s) => s.chars))}
      <div class="totals">
        <Stat label="Symbols you see" value={String(symbols.length)} />
        <Stat label="Characters" value={String(chars.length)} />
        <Stat label="Bytes" value={String(chars.flatMap((c) => c.bytes).length)} />
      </div>
      <ol>
        {#each symbols as { symbol, chars }, i (i)}
          <li>
            <span class="symbol">{symbol === ' ' ? '␣' : symbol}</span>
            <span class="chars">
              {#each chars as { point, bytes }, j (j)}<span class="char"><span>{point}</span><b>{bytes.join(' ')}</b></span>{/each}
            </span>
          </li>
        {/each}
      </ol>
    {/snippet}
  </Outcome>
</div>

<style>
  .explorer { display: grid; gap: 1.25rem; }
  .explorer > :global(*) { min-inline-size: 0; }
  .row, ol, .chars { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  .totals { display: grid; gap: 1rem; grid-template-columns: repeat(auto-fit, minmax(8rem, 1fr)); margin-block-end: 1rem; }
  ol { list-style: none; margin: 0; padding: 0; }
  li { display: grid; gap: 0.35rem; justify-items: center; align-content: start; padding: 0.6rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); }
  .symbol { font-size: 1.75rem; line-height: 1.3; }
  .chars { justify-content: center; }
  .char { display: grid; justify-items: center; font-family: var(--tx-type-code-family); font-size: 0.75rem; line-height: 1.5; }
  .char span { color: var(--tx-muted-foreground); }
</style>
