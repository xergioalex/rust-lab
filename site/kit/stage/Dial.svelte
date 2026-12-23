<script lang="ts">
import { Slider } from 'texuli/slider';

interface Props {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
}
let { label, value = $bindable(), min, max, step = 1 }: Props = $props();
</script>

<div>
<Slider {label} {min} {max} {step} {value} showValue onValueChange={(next) => { value = Number(next); }} />
</div>

<style>
  /* As wide as the track, so the value stays next to it. */
  div { max-inline-size: 20rem; }
</style>
