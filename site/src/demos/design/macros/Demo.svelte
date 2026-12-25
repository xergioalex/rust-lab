<script lang="ts">
import Recorded from '@kit/stage/Recorded.svelte';
import type { DemoProps } from '@kit/stage/types.ts';

let { recording }: DemoProps = $props();
const notes = {
  run: '`derive` promises that a coffee can be printed and compared. Nobody wrote that code.',
  derive: 'The same file after the macros ran. This is what the compiler really reads.',
  recipe: 'A macro of our own: it turns a little menu language into ordinary pushes to a list.',
  wrong:
    'A macro has a grammar. This line does not fit, and the error says which rule it was trying.',
};
</script>

{#if recording}<Recorded {recording} {notes} label="Choose a step" />{/if}
