<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Alert } from 'texuli/alert';
import { Badge } from 'texuli/badge';
import { Field } from 'texuli/field';
import { Input } from 'texuli/input';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const servers = [
  { value: 'c', label: 'C' },
  { value: 'simple', label: 'Rust' },
  { value: 'careful', label: 'Rust, careful' },
] as const;
const SECRET = ' user=ana; password=correct-horse-battery; card=0000-0000-0000-0000; ';
let server = $state<(typeof servers)[number]['value']>('c');
let word = $state('hello');
let declared = $state(5);
const message = $derived(word.replace(/[^ -~]/g, '?').slice(0, 40));

interface Server {
  memory: WebAssembly.Memory;
  message(): number;
  answer(): number;
  arrive(length: number): void;
  echo(declared: number): number;
}
let c = $state.raw<Server>();
let problem = $state('');
$effect(() => {
  WebAssembly.instantiateStreaming(fetch(wasm.replace('.wasm', '-c.wasm'))).then(
    ({ instance }) => {
      c = instance.exports as unknown as Server;
    },
    () => {
      problem = 'The module in C did not load. Check your connection and start over.';
    },
  );
});
/** The real C program. It answers with whatever is in its memory. */
const leak = $derived.by(() => {
  if (!c) return '';
  new Uint8Array(c.memory.buffer).set(new TextEncoder().encode(message), c.message());
  c.arrive(message.length);
  const length = c.echo(declared);
  return new TextDecoder().decode(new Uint8Array(c.memory.buffer, c.answer(), length));
});
$effect(() => {
  if (server !== 'c') program.run(`${server} ${declared} ${message}`);
});
const lies = $derived(declared > message.length);
const memory = $derived((message + SECRET).split(''));
const scene = $derived(
  problem
    ? 'crash'
    : server === 'c'
      ? c
        ? 'done'
        : 'waiting'
      : program.output || program.crash
        ? 'done'
        : 'waiting',
);
$effect(() => () => program.close());
</script>

<div class="page" data-state={scene}>
  {#if problem}<Alert tone="error" title="The scene did not open">{problem}</Alert>{/if}
  <Choices label="Server" bind:value={server} options={servers} />
  <div class="row">
    <Field label="The visitor says">{#snippet children(control)}<Input {...control.props} bind:value={word} maxlength={40} />{/snippet}</Field>
    <Dial label="And swears that it has this many letters" bind:value={declared} min={0} max={108} />
  </div>
  <figure>
    <figcaption><Text size="sm" tone="muted">The memory of the server. What the visitor sent, and what was next to it.</Text></figcaption>
    <div class="memory" aria-hidden="true">{#each memory as letter, i (i)}<span class={{ own: i < message.length, taken: i < declared && i >= message.length && server === 'c' }}>{letter}</span>{/each}</div>
  </figure>
  <div class="answer" aria-live="polite">
    <Text weight="medium">What the visitor receives</Text>
    {#if server === 'c'}
      <pre>{leak}</pre>
      {#if lies}<div><Badge variant="destructive">{declared - message.length} letters that were not theirs</Badge></div><Text>And the program ended well. No error, no log, nobody finds out.</Text>
      {:else}<Text>An honest visitor, and everything works. That is why nobody notices the mistake.</Text>{/if}
    {:else if program.crash}
      <Alert tone="warning" title="Rust stopped the program">{program.crash.message}</Alert>
      <Text>The visitor receives nothing. The service fell, and that is bad, but the password did not leave.</Text>
    {:else}
      <pre>{program.text}</pre>
      <Text>{lies ? 'It did not fall and it did not talk. The type obliged whoever wrote it to think about this case.' : 'An honest visitor. All three do the same.'}</Text>
    {/if}
  </div>
</div>

<style>
  .page, .answer { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .answer { gap: 0.75rem; min-block-size: 12rem; align-content: start; }
  .row { display: grid; gap: 1rem 2rem; align-items: end; grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr)); }
  figure { margin: 0; display: grid; gap: 0.5rem; }
  .memory { display: flex; flex-wrap: wrap; font-family: var(--tx-type-code-family); font-size: 0.8125rem; }
  .memory span { inline-size: 1.15rem; line-height: 1.6rem; text-align: center; white-space: pre; border-block-end: 2px solid var(--tx-border); }
  .memory .own { border-color: var(--tx-primary); font-weight: 700; }
  .memory .taken { background: var(--tx-status-danger-soft); color: var(--tx-status-danger-soft-foreground); }
  pre { margin: 0; padding: 0.75rem 1rem; min-block-size: 1.5rem; white-space: pre-wrap; overflow-wrap: anywhere; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); background: var(--tx-muted); font-family: var(--tx-type-code-family); font-size: 0.8125rem; }
</style>
