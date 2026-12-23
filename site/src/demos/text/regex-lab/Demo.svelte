<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Badge } from 'texuli/badge';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { Input, Textarea } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const examples = [
  { label: 'Emails', pattern: String.raw`(?<user>[\w.]+)@(?<site>[\w.]+\w)` },
  { label: 'Dates', pattern: String.raw`(?<year>\d{4})-(?<month>\d\d)` },
  { label: 'Words with ñ or accents', pattern: String.raw`\b\w*[ñáéíóú]\w*\b` },
  { label: 'Not closed', pattern: '(oops' },
];
let pattern = $state(examples[0]?.pattern ?? '');
let text = $state(
  'Ana wrote to ana@pereira.co on 2024-11-03.\nThe answer from li.wei@example.com came in 2025-01.\nMañana hay café y piñata.',
);
$effect(() => program.run(`${pattern.replaceAll('\n', '')}\n${text}`));

interface Piece {
  text: string;
  found?: number;
  groups?: [string, string][];
}

const TRAP = '^(a+)+$';
let rounds = $state.raw<{ letters: number; js: number; rust: number }[]>([]);
let racing = $state(false);
async function race() {
  racing = true;
  rounds = [];
  for (let letters = 14; letters <= 32; letters += 2) {
    const victim = `${'a'.repeat(letters)}!`;
    const start = performance.now();
    new RegExp(TRAP).test(victim);
    const js = performance.now() - start;
    rounds = [...rounds, { letters, js, rust: await program.measure(`${TRAP}\n${victim}`) }];
    await new Promise((next) => setTimeout(next, 60));
    if (js > 150) break;
  }
  racing = false;
}
$effect(() => () => program.close());
</script>

<div class="page">
  <Field label="Pattern">
    {#snippet children(control)}<Input {...control.props} bind:value={pattern} autocomplete="off" spellcheck={false} />{/snippet}
  </Field>
  <div class="row">
    {#each examples as example (example.label)}<Button size="sm" variant="secondary" onclick={() => { pattern = example.pattern; }}>{example.label}</Button>{/each}
  </div>
  <Field label="Text">
    {#snippet children(control)}<Textarea {...control.props} bind:value={text} rows={4} spellcheck={false} />{/snippet}
  </Field>
  <Outcome {program}>
    {#snippet children(answer)}
      {#if answer.startsWith('error ')}
        <div><Badge variant="destructive">That pattern does not work</Badge></div>
        <pre>{answer.slice(6)}</pre>
      {:else}
        {const pieces = $derived(JSON.parse(answer) as Piece[])}
        {const matches = $derived(pieces.filter((piece) => piece.found))}
        <p class="painted">{#each pieces as piece, i (i)}{#if piece.found}<mark>{piece.text}</mark>{:else}{piece.text}{/if}{/each}</p>
        <Text><strong>{matches.length}</strong> {matches.length === 1 ? 'match' : 'matches'}</Text>
        <ul>
          {#each matches.slice(0, 20) as { found, text, groups } (found)}
            <li><code>{text}</code>{#each groups ?? [] as [name, value], i (i)} <span class="group">{name}: <code>{value}</code></span>{/each}</li>
          {/each}
        </ul>
      {/if}
    {/snippet}
  </Outcome>
  <section aria-label="The pattern that freezes">
    <Text weight="semibold">The pattern that freezes</Text>
    <Text>Look for <code>{TRAP}</code> in a row of letters “a” that ends in “!”. There is no match. How long does it take to be sure?</Text>
    <div><Button onclick={race} loading={racing} loadingLabel="Racing">Race JavaScript and Rust</Button></div>
    <div role="status">
      {#if rounds.length}
        <table>
          <thead><tr><th scope="col">Letters</th><th scope="col">JavaScript</th><th scope="col">Rust</th></tr></thead>
          <tbody>{#each rounds as { letters, js, rust } (letters)}<tr><th scope="row">{letters}</th><td>{js.toFixed(1)} ms</td><td>{rust.toFixed(1)} ms</td></tr>{/each}</tbody>
        </table>
      {/if}
    </div>
  </section>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .row { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  .painted { margin: 0; white-space: pre-wrap; line-height: 1.9; }
  mark { background: var(--tx-status-warning-soft); color: var(--tx-status-warning-soft-foreground); border-radius: 3px; padding: 0.15em 0.1em; }
  pre { margin: 0; overflow: auto; }
  ul { margin: 0; }
  .group { margin-inline-start: 0.75rem; }
  section { display: grid; gap: 0.75rem; padding-block-start: 1.25rem; border-block-start: 1px solid var(--tx-border); }
  table { border-collapse: collapse; font-variant-numeric: tabular-nums; }
  th, td { padding: 0.3rem 1.5rem 0.3rem 0; text-align: start; }
</style>
