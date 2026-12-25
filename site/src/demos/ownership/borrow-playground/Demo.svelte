<script lang="ts">
import Recorded from '@kit/stage/Recorded.svelte';
import type { DemoProps } from '@kit/stage/types.ts';

let { recording }: DemoProps = $props();
const notes = {
  original: 'Someone looks at the first song, finishes, and only then the list grows. No conflict.',
  late: 'The same lines in another order. Growing the list may move it to a new place in memory, and `first` would point at the old one.',
  two: 'Two people hold the pen at the same time. Rust allows only one.',
  given: '`play` took the whole list, not a look at it. When `play` ended, the list was gone.',
  lent: 'One `&` changes the deal: `play` only looks, and the list comes back.',
  fixed:
    'In Rust things do not change unless you say `mut`. The compiler even writes the correction for you.',
};
</script>

{#if recording}<Recorded {recording} {notes} label="Choose a program" />{/if}
