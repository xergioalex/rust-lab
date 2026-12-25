<script lang="ts">
import { Badge } from 'texuli/badge';
import { Code } from 'texuli/kbd-code';
import { Text } from 'texuli/typography';
import Choices from './Choices.svelte';
import type { Recording } from './types.ts';

interface Props {
  recording: Recording;
  label: string;
  /** What to notice in each step, by its id. */
  notes: Record<string, string>;
  /** What a good and a bad end are called. */
  verdicts?: readonly [string, string];
}
let { recording, label, notes, verdicts = ['Accepted', 'Refused'] }: Props = $props();

const options = $derived(recording.steps.map((step) => ({ value: step.id, label: step.title })));
// svelte-ignore state_referenced_locally
let chosen = $state(recording.steps[0]?.id ?? '');
const step = $derived(recording.steps.find((s) => s.id === chosen));
const accepted = $derived(step?.expect === 'accepted');
/** Lines of the program that the tool points at. */
const marked = $derived.by(() => {
  const lines = new Set<number>();
  if (!step || accepted) return lines;
  const name = (step.file.split('/').at(-1) ?? '').replace(/[.]/g, '\\.');
  for (const [, line] of step.output.matchAll(new RegExp(`${name}:(\\d+)`, 'g')))
    lines.add(Number(line));
  return lines;
});
</script>

<div class="recorded" data-state="done">
  <Choices {label} {options} bind:value={chosen} />
  {#if step}
    <Text>{#each (notes[step.id] ?? '').split('`') as part, i (i)}{#if i % 2}<Code>{part}</Code>{:else}{part}{/if}{/each}</Text>
    <div class="panes">
      <figure>
        <figcaption><Text as="span" size="sm" tone="muted" mono>{step.file}</Text></figcaption>
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <pre tabindex="0" aria-label="Program"><code>{#each step.source.trimEnd().split('\n') as line, i (i)}<span class={{ marked: marked.has(i + 1) }}><i aria-hidden="true">{i + 1}</i>{line}{'\n'}</span>{/each}</code></pre>
      </figure>
      <figure aria-live="polite">
        <figcaption><Badge variant={accepted ? 'success' : 'destructive'}>{verdicts[accepted ? 0 : 1]}{step.code ? ` · ${step.code}` : ''}</Badge></figcaption>
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <pre tabindex="0" aria-label="What the tool answered"><code>{step.output}</code></pre>
      </figure>
    </div>
  {/if}
</div>

<style>
  .recorded { display: grid; gap: 1.25rem; }
  .panes { display: grid; gap: 1.25rem; }
  figure { margin: 0; min-inline-size: 0; display: grid; gap: 0.5rem; align-content: start; }
  pre { margin: 0; padding: 1rem 0; overflow: auto; max-block-size: 30rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); background: var(--tx-muted); font-family: var(--tx-type-code-family); font-size: 0.8125rem; line-height: 1.6; }
  code { display: block; inline-size: max-content; min-inline-size: 100%; box-sizing: border-box; padding-inline: 1rem; font: inherit; }
  pre span { display: block; margin-inline: -1rem; padding-inline: 1rem; }
  i { display: inline-block; inline-size: 2rem; font-style: normal; color: var(--tx-muted-foreground); user-select: none; }
  .marked { background: var(--tx-status-danger-soft); color: var(--tx-status-danger-soft-foreground); }
  .marked i { color: inherit; }
  @media (min-width: 64rem) { .panes { grid-template-columns: 1fr 1.25fr; } }
</style>
