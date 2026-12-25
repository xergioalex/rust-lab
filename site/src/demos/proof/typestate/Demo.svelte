<script lang="ts">
import Recorded from '@kit/stage/Recorded.svelte';
import type { DemoProps } from '@kit/stage/types.ts';

let { recording }: DemoProps = $props();
const notes = {
  good: 'A closed door can open, and an open door can close. The state lives in the type and takes no memory.',
  twice:
    '`open` does not exist for an open door. The error is not "invalid operation": the operation is not there.',
  old: 'Opening consumed the closed door. The old variable is a memory of something that no longer exists.',
};
</script>

{#if recording}<Recorded {recording} {notes} label="Choose a program" />{/if}
