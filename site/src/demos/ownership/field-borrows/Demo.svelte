<script lang="ts">
import Recorded from '@kit/stage/Recorded.svelte';
import type { DemoProps } from '@kit/stage/types.ts';

let { recording }: DemoProps = $props();
const notes = {
  fields: 'The name and the score are different places in memory, and Rust can see it.',
  method:
    'Now a method lends the name. Its signature says "I borrow the player", the whole player, so the score is locked too.',
  seats:
    'Seats 0 and 3 are different, as any person can see. Rust only sees "two pieces of the same row".',
  split: '`split_at_mut` cuts the row in two parts that cannot overlap. Now each side can change.',
};
</script>

{#if recording}<Recorded {recording} {notes} label="Choose a program" />{/if}
