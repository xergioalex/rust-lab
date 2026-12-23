<script lang="ts">
import Recorded from '@kit/stage/Recorded.svelte';
import type { DemoProps } from '@kit/stage/types.ts';

let { recording }: DemoProps = $props();
const notes = {
  ask: 'Tables, a join and an average. Everything here is Rust: no line of the original SQLite takes part.',
  share:
    'Turso writes the file and closes it. Then the original SQLite, in C, opens it and checks it.',
  limits: 'Four harder requests, to see how far it goes today.',
};
</script>

{#if recording}<Recorded {recording} {notes} label="Choose a recording" />{/if}
