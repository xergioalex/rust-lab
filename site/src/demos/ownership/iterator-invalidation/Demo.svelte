<script lang="ts">
import Recorded from '@kit/stage/Recorded.svelte';
import type { DemoProps } from '@kit/stage/types.ts';

let { recording }: DemoProps = $props();
const notes = {
  cpp: 'g++ with -Wall and -Wextra, its usual warnings. It has nothing to say.',
  asan: 'The same C++ with a memory detector inside. The list moved when it grew, and the loop kept reading the old place.',
  rust: 'The same loop in Rust. The `for` is looking at the list, so nobody can change it until it ends.',
  fixed: 'What the compiler suggested: write the changes down and apply them after the loop.',
};
</script>

{#if recording}<Recorded {recording} {notes} label="Choose a step" />{/if}
