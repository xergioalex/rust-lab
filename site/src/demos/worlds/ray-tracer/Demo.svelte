<script lang="ts">
import Dial from '@kit/stage/Dial.svelte';
import type { DemoProps } from '@kit/stage/types.ts';
import World, { type Moment } from '@kit/stage/World.svelte';
import { Switch } from 'texuli/choice';
import { Text } from 'texuli/typography';

let { wasm, still }: DemoProps = $props();
const WIDTH = 480;
const HEIGHT = 300;
let angle = $state(20);
let night = $state(false);
let rays = $state(0);
const config = $derived([1, WIDTH, HEIGHT, angle, Number(night)]);
let pixels = 12_000;
/** Works as much as fits in a picture, on a fast computer or on a slow one. */
function budget({ ms }: Moment): number[] {
  if (still) pixels = WIDTH * HEIGHT;
  else if (ms > 0)
    pixels = Math.round(Math.min(WIDTH * HEIGHT, Math.max(1500, pixels * Math.min(1.3, 12 / ms))));
  rays += pixels;
  return [pixels];
}
$effect(() => {
  void config;
  rays = 0;
});
</script>

<div class="page">
  <World {wasm} {still} {config} width={WIDTH} height={HEIGHT} ahead={12} input={budget} label="Three large balls, of chalk, glass and metal, among many small ones" />
  <Text tabular><strong>{(rays / (WIDTH * HEIGHT)).toFixed(1)}</strong> rays per pixel so far. It gets better while you look.</Text>
  <div class="dials">
    <Dial label="Walk around, in degrees" bind:value={angle} min={0} max={360} step={5} />
    <Switch bind:checked={night} label="Night, with lamps" />
  </div>
</div>

<style>
  .page { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .dials { display: grid; gap: 0.75rem 2rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); }
</style>
