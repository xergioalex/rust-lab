<script lang="ts">
import Recorded from '@kit/stage/Recorded.svelte';
import type { DemoProps } from '@kit/stage/types.ts';

let { recording }: DemoProps = $props();
const notes = {
  borrowed:
    'Two threads read parts of one list. The scope does not end until both are back, so lending is safe.',
  escapes:
    '`thread::spawn` promises nothing about when the thread ends. It could still be reading when the list is gone.',
  rc: '`Rc` counts its owners with an ordinary number, and we just saw what threads do to ordinary numbers. The compiler knows.',
  panics: 'A worker falls. The others and the main program find out through a `Result` and go on.',
};
</script>

{#if recording}<Recorded {recording} {notes} label="Choose a program" />{/if}
