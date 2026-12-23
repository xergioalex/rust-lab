<script lang="ts">
import { Badge } from 'texuli/badge';
import { Code } from 'texuli/kbd-code';
import { Text } from 'texuli/typography';

interface Props {
  source: string;
  problems: { line: number; column: number; rule: string; message: string; fix?: boolean }[];
}
let { source, problems }: Props = $props();
const lines = $derived(source.split('\n'));
</script>

{#if problems.length === 0}
  <Text weight="medium">Not a single complaint.</Text>
{:else}
  <ol>
    {#each problems as { line, column, rule, message, fix }, i (i)}
      <li>
        <div class="head"><Badge variant={rule.includes('syntax') ? 'destructive' : 'warning'}>{rule}</Badge>{#if fix}<Badge variant="success">can fix it</Badge>{/if}<Text as="span" size="sm" tone="muted" tabular>line {line}, column {column}</Text></div>
        <Text size="sm">{message}</Text>
        {#if lines[line - 1]?.trim()}<Code>{lines[line - 1]?.trim()}</Code>{/if}
      </li>
    {/each}
  </ol>
{/if}

<style>
  ol { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.75rem; min-inline-size: 0; }
  li { display: grid; gap: 0.35rem; justify-items: start; padding-block-end: 0.75rem; border-block-end: 1px solid var(--tx-border); min-inline-size: 0; }
  li :global(code) { max-inline-size: 100%; overflow-wrap: anywhere; white-space: pre-wrap; }
  .head { display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center; }
</style>
