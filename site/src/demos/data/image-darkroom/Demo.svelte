<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Field } from 'texuli/field';
import { FileUpload } from 'texuli/file-upload';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const looks = [
  { value: 'none', label: 'As it is' },
  { value: 'gray', label: 'Gray' },
  { value: 'sepia', label: 'Sepia' },
  { value: 'negative', label: 'Negative' },
  { value: 'soft', label: 'Soft' },
] as const;
const formats = [
  { value: 'jpeg', label: 'JPEG' },
  { value: 'png', label: 'PNG' },
  { value: 'webp', label: 'WebP, lossless' },
] as const;
let look = $state<(typeof looks)[number]['value']>('none');
let format = $state<(typeof formats)[number]['value']>('jpeg');
let width = $state(960);
let brightness = $state(0);
let quality = $state(80);
let file = $state.raw(new Uint8Array());
$effect(() => {
  const order = new TextEncoder().encode(`${width} ${look} ${brightness} ${quality} ${format}\n`);
  const input = new Uint8Array(order.length + file.length);
  input.set(order);
  input.set(file, order.length);
  program.run(input);
});

let photo = $state.raw({ url: '', sizes: [0, 0, 1, 1], bytes: 0, type: '' });
let problem = $state('');
$effect(() => {
  const { output } = program;
  if (!output) return;
  if (output[0]) {
    problem = new TextDecoder().decode(output.subarray(4));
    return;
  }
  problem = '';
  const saved = output.slice(20);
  // The first bytes say what kind of picture it is.
  const type = saved[0] === 0xff ? 'jpeg' : saved[0] === 0x89 ? 'png' : 'webp';
  const url = URL.createObjectURL(new Blob([saved], { type: `image/${type}` }));
  photo = {
    url,
    sizes: [...new Uint32Array(output.slice(4, 20).buffer)],
    bytes: saved.length,
    type,
  };
  return () => URL.revokeObjectURL(url);
});
const weight = (bytes: number) =>
  bytes < 1e6 ? `${(bytes / 1000).toFixed(1)} KB` : `${(bytes / 1e6).toFixed(2)} MB`;
$effect(() => () => program.close());
</script>

<div class="page">
  <Outcome {program}>
    {#snippet children()}
      {#if problem}<Text>That file did not open: {problem}</Text>
      {:else if photo.url}
        <img src={photo.url} width={photo.sizes[2]} height={photo.sizes[3]} alt={file.length ? 'Your photo, developed' : 'A drawn landscape with mountains and a low sun, developed'} />
        <Text>
          From {photo.sizes[0]} × {photo.sizes[1]}{file.length ? ` (${weight(file.length)})` : ''} to {photo.sizes[2]} × {photo.sizes[3]}:
          <strong>{weight(photo.bytes)}</strong>. <a href={photo.url} download={`darkroom.${photo.type}`}>Save it</a>
        </Text>
      {/if}
    {/snippet}
  </Outcome>
  <div class="controls">
    <Choices label="Look" options={looks} bind:value={look} />
    <Choices label="Format" options={formats} bind:value={format} />
    <Dial label="Width" bind:value={width} min={32} max={2000} step={16} />
    <Dial label="Brightness" bind:value={brightness} min={-150} max={150} />
    {#if format === 'jpeg'}<Dial label="JPEG quality" bind:value={quality} min={1} max={100} />{/if}
    <Field label="A photo of yours" description="JPEG, PNG or WebP. It never leaves this page.">
      {#snippet children(control)}
        <FileUpload {...control.props} variant="compact" labels={{ description: 'Drop a photo here or choose one.', empty: '' }} accept="image/jpeg,image/png,image/webp" multiple={false} maxSize={25 * 1024 * 1024} onFilesAdd={async ([first]) => { if (first) file = new Uint8Array(await first.arrayBuffer()); }} />
      {/snippet}
    </Field>
  </div>
</div>

<style>
  .page { display: grid; gap: 1.5rem; min-inline-size: 0; }
  .controls { display: grid; gap: 1.25rem 2rem; align-items: start; grid-template-columns: repeat(auto-fit, minmax(min(100%, 18rem), 1fr)); }
  img { display: block; max-inline-size: 100%; max-block-size: 32rem; inline-size: auto; block-size: auto; border-radius: var(--tx-shape-radius-md); }
  a { color: var(--tx-link); }
</style>
