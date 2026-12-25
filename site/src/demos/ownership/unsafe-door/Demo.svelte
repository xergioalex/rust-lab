<script lang="ts">
import Recorded from '@kit/stage/Recorded.svelte';
import type { DemoProps } from '@kit/stage/types.ts';

let { recording }: DemoProps = $props();
const notes = {
  closed: 'Following a raw pointer may read anything, so ordinary Rust does not allow it.',
  open: 'Inside `unsafe` you can. The comment says why it is right, and here it is true.',
  far: 'One position too far. The word `unsafe` means "trust me", and the compiler did.',
  miri: 'Miri runs the program step by step and checks every promise. It finds the exact spot.',
};
</script>

{#if recording}<Recorded {recording} {notes} label="Choose a step" />{/if}
