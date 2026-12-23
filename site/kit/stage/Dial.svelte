<script lang="ts">
import { Slider } from 'texuli/slider';

interface Props {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  /** Without separators: a year is not a quantity. */
  plain?: boolean;
}
let { label, value = $bindable(), min, max, step = 1, plain = false }: Props = $props();
</script>

<div>
<Slider {label} {min} {max} {step} {value} showValue formatValue={plain ? String : undefined} onValueChange={(next) => { value = Number(next); }} />
</div>

<style>
  /* As wide as the track, so the value stays next to it. */
  div { max-inline-size: 20rem; }
</style>
