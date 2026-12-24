<script lang="ts" generics="T extends string">
import { onMount } from 'svelte';
import { ToggleGroup, ToggleGroupItem } from 'texuli/toggle';
import { Text } from 'texuli/typography';

interface Props {
  label: string;
  value: T;
  options: readonly { value: T; label: string }[];
  /** Shows the label above, for a page with more than one question. */
  visible?: boolean;
}
let { label, value = $bindable(), options, visible = false }: Props = $props();
/** The page arrives before its program: a button that cannot answer yet has to say so. */
let awake = $state(false);
onMount(() => {
  awake = true;
});
</script>

{#if visible}<Text size="sm" weight="semibold" aria-hidden="true">{label}</Text>{/if}
<ToggleGroup aria-label={label} deselectable={false} disabled={!awake} wrap variant="outline" size="sm" {value}
  onValueChange={(next) => { if (next) value = next as T; }}>
  {#each options as option (option.value)}
    <ToggleGroupItem value={option.value}>{option.label}</ToggleGroupItem>
  {/each}
</ToggleGroup>
