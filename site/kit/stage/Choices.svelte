<script lang="ts" generics="T extends string">
import { ToggleGroup, ToggleGroupItem } from 'texuli/toggle';

interface Props {
  label: string;
  value: T;
  options: readonly { value: T; label: string }[];
}
let { label, value = $bindable(), options }: Props = $props();
</script>

<ToggleGroup aria-label={label} deselectable={false} wrap variant="outline" size="sm" {value}
  onValueChange={(next) => { if (next) value = next as T; }}>
  {#each options as option (option.value)}
    <ToggleGroupItem value={option.value}>{option.label}</ToggleGroupItem>
  {/each}
</ToggleGroup>
