<script lang="ts">
import { type Component, onMount } from 'svelte';
import { Alert } from 'texuli/alert';
import { Button } from 'texuli/button';
import { Kbd } from 'texuli/kbd-code';
import { Text } from 'texuli/typography';
import type { DemoProps, Recording } from './types.ts';

interface Props {
  path: string;
  title: string;
  wasm: string;
  recording?: Recording;
  previous?: string;
  next?: string;
}
let { path, title, wasm, recording, previous, next }: Props = $props();

const demos = import.meta.glob<{ default: Component<DemoProps> }>('/src/demos/*/*/Demo.svelte');
let Demo = $state.raw<Component<DemoProps> | undefined>();
let problem = $state('');
let round = $state(0);
let still = $state(false);
let full = $state(false);
let canFill = $state(false);
let stage: HTMLElement;

onMount(() => {
  const motion = matchMedia('(prefers-reduced-motion: reduce)');
  const update = () => {
    still = motion.matches;
  };
  update();
  canFill = document.fullscreenEnabled;
  motion.addEventListener('change', update);
  void open();
  return () => motion.removeEventListener('change', update);
});

async function open() {
  problem = '';
  if (wasm && typeof WebAssembly === 'undefined') {
    problem =
      'This browser has WebAssembly turned off, so the demo cannot run. The explanation and the code below still work.';
    return;
  }
  try {
    const load = demos[path];
    if (!load) throw new Error('missing');
    Demo = (await load()).default;
  } catch {
    problem = 'The demo did not load. Check your connection and try again.';
  }
}

const fill = () =>
  document.fullscreenElement ? document.exitFullscreen() : stage.requestFullscreen();
const again = () => {
  round += 1;
};

/** Shortcuts work only while the stage itself has the focus. */
function shortcut(event: KeyboardEvent) {
  if (event.target !== stage || event.ctrlKey || event.metaKey || event.altKey) return;
  if (event.key === 'f' && canFill) void fill();
  else if (event.key === 'r') again();
  else if (event.key === 'n' && next) location.href = next;
  else if (event.key === 'p' && previous) location.href = previous;
}
</script>

<svelte:document onfullscreenchange={() => { full = document.fullscreenElement === stage; }} />

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<section class={['stage', { full }]} aria-label={`Demo: ${title}`} tabindex="0" bind:this={stage} onkeydown={shortcut}>
  <div class="content">
    {#if problem}
      <Alert tone="warning" title="The demo is not running">{problem}</Alert>
    {:else if Demo}
      {#key round}<Demo {wasm} {still} {recording} />{/key}
    {:else}
      <Text tone="muted">Preparing the demo…</Text>
    {/if}
  </div>
  <div class="tools">
    <Button size="sm" variant="ghost" onclick={again}>Start over</Button>
    {#if canFill}<Button size="sm" variant="ghost" onclick={fill}>{full ? 'Exit full screen' : 'Full screen'}</Button>{/if}
    <span class="keys"><Text as="span" size="xs" tone="muted">On the frame: <Kbd>R</Kbd> restart <Kbd>F</Kbd> full screen</Text></span>
  </div>
</section>

<style>
  .stage { border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-lg); background: var(--tx-surface); }
  .content { padding: clamp(1rem, 3vw, 2rem); min-block-size: 20rem; }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; padding: 0.5rem 1rem; border-block-start: 1px solid var(--tx-border); }
  .keys { margin-inline-start: auto; }
  .full { display: flex; flex-direction: column; overflow: auto; border-radius: 0; }
  .full .content { flex: 1; inline-size: min(100%, 80rem); margin-inline: auto; }
  @media (hover: none) { .keys { display: none; } }
</style>
