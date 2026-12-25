<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Alert } from 'texuli/alert';
import { Switch } from 'texuli/choice';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
let closed = $state(true);
let stopped = $state(false);
$effect(() => program.run([closed && 'close', stopped && 'stop'].filter(Boolean).join(' ')));
const parse = (line: string) => {
  const [state = '', what = ''] = line.split('|');
  const [floor, door, motor, calls] = state.split(' ');
  return {
    floor: Number(floor),
    open: door === 'open',
    moving: motor === 'moving',
    calls: Number(calls),
    what,
  };
};
$effect(() => () => program.close());
</script>

<div class="model">
  <div class="rules">
    <Switch bind:checked={closed} label="Check that the door is closed before moving" />
    <Switch bind:checked={stopped} label="Check that it has stopped before opening" />
  </div>
  <Outcome {program}>
    {#snippet children(answer)}
      {const [verdict = '', ...story] = $derived(answer.split('\n'))}
      {const [result, states, steps] = $derived(verdict.split(' '))}
      {#if result === 'safe'}
        <Alert tone="success" title="Safe in every situation">It visited all {states} situations and {steps} steps between them. In none of them does the elevator move with the door open.</Alert>
      {:else}
        <Alert tone="error" title="It found a disaster">The elevator moves with the door open. This is the shortest story it found, after seeing {states} situations.</Alert>
        <ol>
          {#each story.map(parse) as moment, i (i)}
            <li class={{ bad: moment.open && moment.moving }}>
              <span class="shaft" role="img" aria-label={`Floor ${moment.floor}, door ${moment.open ? 'open' : 'closed'}, ${moment.moving ? 'moving' : 'still'}`}>
                {#each [3, 2, 1, 0] as floor (floor)}
                  <span class={{ here: floor === moment.floor, open: floor === moment.floor && moment.open, called: moment.calls & (1 << floor) }}>{floor}</span>
                {/each}
              </span>
              <Text size="sm">{moment.what}</Text>
              <Text size="xs" tone="muted">{moment.open ? 'door open' : 'door closed'}, {moment.moving ? 'moving' : 'still'}</Text>
            </li>
          {/each}
        </ol>
      {/if}
    {/snippet}
  </Outcome>
</div>

<style>
  .model, .rules { display: grid; gap: 1.25rem; }
  .rules { gap: 0.75rem; }
  ol { list-style: none; margin: 0.5rem 0 0; padding: 0; display: grid; gap: 1rem; grid-template-columns: repeat(auto-fit, minmax(8rem, 1fr)); }
  li { display: grid; gap: 0.35rem; justify-items: center; align-content: start; text-align: center; padding: 0.75rem; border: 1px solid var(--tx-border); border-radius: var(--tx-shape-radius-md); }
  .bad { border: 2px solid var(--tx-primary); }
  .shaft { display: grid; gap: 2px; }
  .shaft span { inline-size: 3rem; padding-block: 0.15rem; border: 1px solid var(--tx-border); font-size: 0.875rem; }
  .shaft .called { border-color: var(--tx-foreground); font-weight: 700; }
  .shaft .here { background: var(--tx-foreground); color: var(--tx-background); }
  .shaft .open { background: var(--tx-primary); color: var(--tx-primary-foreground); }
  .rules { max-inline-size: 28rem; }
</style>
