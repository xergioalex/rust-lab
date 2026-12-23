<script lang="ts">
import { Text } from 'texuli/typography';

export interface Span {
  from: number;
  to: number;
  /** `wait` is drawn with stripes, `stop` with a dashed edge: never by color alone. */
  kind: 'work' | 'wait' | 'stop';
  label: string;
}
interface Props {
  label: string;
  rows: { name: string; spans: Span[] }[];
  /** End of the scale, so several charts can share it. */
  end: number;
  unit?: string;
}
let { label, rows, end, unit = 'ms' }: Props = $props();

let shown = $state('');
const step = $derived([1, 2, 5, 10, 20, 50, 100, 200, 500].find((s) => end / s <= 5) ?? 1000);
const ticks = $derived(Array.from({ length: Math.floor(end / step) + 1 }, (_, i) => i * step));
const at = (value: number) => `${(value / end) * 100}%`;
const tell = (name: string, span: Span) =>
  `${name}: ${span.label}, ${span.from} to ${span.to} ${unit}`;
</script>

<figure>
  <div class="chart" role="img" aria-label={label}>
    {#each rows as { name, spans } (name)}
      <span class="name">{name}</span>
      <div class="lane">
        {#each ticks as tick (tick)}<i style:inset-inline-start={at(tick)}></i>{/each}
        {#each spans as span, i (i)}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <span
            class={['span', span.kind]}
            style:inset-inline-start={at(span.from)}
            style:inline-size={at(span.to - span.from)}
            onpointerenter={() => { shown = tell(name, span); }}
          ></span>
        {/each}
      </div>
    {/each}
    <span></span>
    <div class="axis">{#each ticks as tick (tick)}<span style:inset-inline-start={at(tick)}>{tick}</span>{/each}</div>
  </div>
  <Text size="sm" tone="muted">{shown || `Time in ${unit}. Point at a bar to read it.`}</Text>
  <details>
    <summary>See the numbers</summary>
    <ul>{#each rows as { name, spans } (name)}{#each spans as span, i (i)}<li>{tell(name, span)}</li>{/each}{/each}</ul>
  </details>
</figure>

<style>
  figure { margin: 0; display: grid; gap: 0.5rem; }
  .chart { display: grid; grid-template-columns: auto 1fr; gap: 0.5rem 0.75rem; align-items: center; padding-inline-end: 1.25rem; }
  .name { font-size: 0.875rem; }
  .lane { position: relative; block-size: 1.75rem; }
  .lane i { position: absolute; inset-block: -0.25rem; border-inline-start: 1px solid var(--tx-border); }
  .span { position: absolute; inset-block: 0.25rem; min-inline-size: 2px; box-sizing: border-box; border-radius: 4px; border: 1px solid var(--tx-surface); }
  .work { background: var(--tx-primary); }
  .wait { border-color: var(--tx-muted-foreground); background: repeating-linear-gradient(135deg, var(--tx-muted-foreground) 0 1px, transparent 1px 6px); }
  .stop { background: var(--tx-muted); border: 2px dashed var(--tx-muted-foreground); }
  .axis { position: relative; block-size: 1.25rem; font-size: 0.75rem; color: var(--tx-muted-foreground); }
  .axis span { position: absolute; transform: translateX(-50%); }
  summary { cursor: pointer; font-size: 0.875rem; }
  ul { columns: 14rem; font-size: 0.8125rem; }
</style>
