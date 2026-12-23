<script lang="ts">
import type { Snippet } from 'svelte';
import { Alert } from 'texuli/alert';
import { Text } from 'texuli/typography';
import type { Program } from './program.svelte.ts';

interface Props {
  program: Program;
  size?: 'md' | 'lg' | 'figure';
  mono?: boolean;
  /** Draws the answer in its own way. */
  children?: Snippet<[string]>;
}
let { program, size = 'lg', mono = false, children }: Props = $props();

const TITLES = {
  panic: 'The program stopped on purpose',
  trap: 'The program stopped',
  timeout: 'It took too long',
};
const time = $derived(
  program.ms === undefined ? '' : program.ms < 0.1 ? 'under 0.1 ms' : `${program.ms.toFixed(1)} ms`,
);
</script>

<div class="outcome" aria-live="polite" data-state={program.crash ? 'crash' : program.output ? 'done' : 'waiting'}>
  {#if program.crash}
    <Alert tone="error" title={TITLES[program.crash.kind]}>
      {program.crash.message}
      {#if program.crash.where}<br /><code>{program.crash.where}</code>{/if}
    </Alert>
  {:else if program.output}
    {#if children}{@render children(program.text)}{:else}<Text {size} {mono} as="p" data-output>{program.text}</Text>{/if}
    <Text size="xs" tone="muted" aria-hidden="true">Computed in {time}</Text>
  {:else}
    <Text tone="muted">Loading the module…</Text>
  {/if}
</div>

<style>
  .outcome { display: grid; gap: 0.5rem; align-content: start; min-block-size: 7rem; overflow-wrap: anywhere; }
</style>
