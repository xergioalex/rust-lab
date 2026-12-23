<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Button } from 'texuli/button';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const friends = ['ana', 'luis', 'sara'];
const ways = [
  { value: 'move', label: 'Hand it over' },
  { value: 'clone', label: 'Give a copy' },
] as const;
let way = $state<(typeof ways)[number]['value']>('move');
let actions = $state<string[]>([]);
let dragged = $state<number | undefined>();
$effect(() => program.run(actions.join('\n')));

const act = (action: string) => {
  actions = [...actions, action].slice(-40);
};
const line = $derived.by(() => {
  const [action, from = 0, to = 0] = (actions.at(-1) ?? '')
    .split(' ')
    .map((w, i) => (i ? Number(w) : w)) as [string, number?, number?];
  if (action === 'move')
    return `${friends[to]} = ${friends[from]};  // ${friends[from]} has nothing now`;
  if (action === 'clone') return `${friends[to]} = ${friends[from]}.clone();  // now there are two`;
  if (action === 'drop') return `drop(${friends[from]});  // the memory is free`;
  return 'let ana = Guitar::build();';
});
$effect(() => () => program.close());
</script>

<div class="moves">
  <Choices label="How to give" options={ways} bind:value={way} />
  <Outcome {program}>
    {#snippet children(text)}
      {const [hands = '', counts = ''] = $derived(text.split('\n'))}
      {const [built, freed] = $derived(counts.split(' '))}
      <ul>
        {#each hands.split(' ') as hand, i (i)}
          {const has = $derived(hand === 'guitar')}
          <li
            class={{ has }}
            ondragover={(event) => event.preventDefault()}
            ondrop={(event) => {
              event.preventDefault();
              if (dragged !== undefined && dragged !== i) act(`${way} ${dragged} ${i}`);
              dragged = undefined;
            }}
          >
            <Text weight="semibold" mono>{friends[i]}</Text>
            <span class="thing" role="img" aria-label={has ? 'has a guitar' : 'has nothing'} draggable={has} ondragstart={() => { dragged = i; }}>{has ? '🎸' : '·'}</span>
            <div class="row">
              {#each friends as friend, to (friend)}
                {#if to !== i}<Button size="sm" variant="secondary" disabled={!has} onclick={() => act(`${way} ${i} ${to}`)}>to {friend}</Button>{/if}
              {/each}
              <Button size="sm" variant="ghost" disabled={!has} onclick={() => act(`drop ${i}`)}>drop</Button>
            </div>
          </li>
        {/each}
      </ul>
      <Text mono size="sm">{line}</Text>
      <Text>Built: <strong>{built}</strong>. Given back to memory: <strong>{freed}</strong>. In use: <strong>{Number(built) - Number(freed)}</strong>.</Text>
    {/snippet}
  </Outcome>
</div>

<style>
  .moves { display: grid; gap: 1.5rem; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 1rem; grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr)); }
  li { display: grid; gap: 0.5rem; justify-items: center; padding: 1rem; border: 2px dashed var(--tx-border); border-radius: var(--tx-shape-radius-lg); }
  .has { border-style: solid; border-color: var(--tx-primary); }
  .thing { font-size: 3.5rem; line-height: 1.2; }
  .has .thing { cursor: grab; }
  .row { display: flex; flex-wrap: wrap; justify-content: center; gap: 0.4rem; }
</style>
