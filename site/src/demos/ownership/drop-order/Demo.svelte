<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Text } from 'texuli/typography';

let { wasm, still }: DemoProps = $props();
const program = new Program(() => wasm);
const stories = [
  { value: 'plain', label: 'A normal evening' },
  { value: 'early', label: 'Turn one off by hand' },
  { value: 'block', label: 'A room inside a block' },
  { value: 'return', label: 'Leave early' },
] as const;
const code = {
  plain: 'kitchen, hall and bedroom, until the function ends',
  early: 'drop(kitchen) in the middle of the evening',
  block: '{ the hall lives only between these braces }',
  return: 'if tired { return; }',
};
const rooms = ['kitchen', 'hall', 'bedroom'];
let story = $state<(typeof stories)[number]['value']>('plain');
let step = $state(0);
let round = $state(0);

const events = $derived(program.text.split('\n').filter(Boolean));
const seen = $derived(events.slice(0, step));
$effect(() => program.run(story));
$effect(() => {
  void round;
  const last = events.length;
  if (still) {
    step = last;
    return;
  }
  step = 0;
  const timer = setInterval(() => {
    step += 1;
    if (step >= last) clearInterval(timer);
  }, 600);
  return () => clearInterval(timer);
});
const lit = (room: string) =>
  seen.findLast((event) => event.endsWith(room))?.startsWith('on ') ?? false;
$effect(() => () => program.close());
</script>

<div class="evening">
  <Choices label="The evening" options={stories} bind:value={story} />
  <Text mono size="sm">{code[story]}</Text>
  <Outcome {program}>
    {#snippet children()}
      <ul class="rooms">
        {#each rooms as room (room)}
          <li class={{ lit: lit(room) }}><span aria-hidden="true">💡</span>{room}<span class="state">{lit(room) ? 'on' : 'off'}</span></li>
        {/each}
      </ul>
      <ol>
        {#each events as event, i (i)}<li class={{ hidden: i >= step }}>{event.startsWith('on') ? 'Light on' : 'Light off'}: {event.split(' ')[1]}</li>{/each}
      </ol>
    {/snippet}
  </Outcome>
  {#if !still}<div><Button size="sm" variant="outline" onclick={() => { round += 1; }}>Play again</Button></div>{/if}
</div>

<style>
  .evening { display: grid; gap: 1.25rem; }
  .rooms { list-style: none; margin: 0; padding: 0; display: grid; gap: 1rem; grid-template-columns: repeat(3, 1fr); }
  .rooms li { display: grid; justify-items: center; padding: 1rem 0.5rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-lg); transition: background 200ms; }
  .rooms span:first-child { font-size: 2.5rem; filter: grayscale(1) opacity(0.4); }
  .rooms .lit { background: var(--tx-status-warning-soft); color: var(--tx-status-warning-soft-foreground); }
  .rooms .lit span:first-child { filter: none; }
  .state { font-size: 0.875rem; }
  ol { margin: 0; padding-inline-start: 1.5rem; columns: 9rem 2; column-gap: 1.5rem; }
  .hidden { visibility: hidden; }
</style>
