<script lang="ts">
import Recorded from '@kit/stage/Recorded.svelte';
import type { DemoProps } from '@kit/stage/types.ts';

let { recording }: DemoProps = $props();
const notes = {
  c: 'Four threads count a million visits each. The program compiles without warnings, and five runs give five different answers, all wrong.',
  rust: 'The same idea in Rust. Each thread wants to change `visits`, and only one can hold it.',
  atomic:
    'An `AtomicU32` is a number made for sharing: adding to it is a single step that nobody can interrupt.',
};
</script>

{#if recording}<Recorded {recording} {notes} label="Choose a program" />{/if}
