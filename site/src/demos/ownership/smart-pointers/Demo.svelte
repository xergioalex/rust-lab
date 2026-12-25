<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Dial from '@kit/stage/Dial.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Alert } from 'texuli/alert';
import { Button } from 'texuli/button';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const links = [
  { value: 'weak', label: 'With a note (Weak)' },
  { value: 'strong', label: 'With a real key (Rc)' },
] as const;
let link = $state<(typeof links)[number]['value']>('weak');
let tenants = $state(3);
let gone = $state(false);
$effect(() => program.run(`${link} ${tenants}`));
$effect(() => {
  void [link, tenants];
  gone = false;
});
$effect(() => () => program.close());
</script>

<div class="flat">
  <Dial label="People with a key" bind:value={tenants} min={1} max={8} />
  <div class="how"><Text size="sm">How does the flat remember its tenants?</Text><Choices label="How the flat remembers its tenants" options={links} bind:value={link} /></div>
  <Outcome {program}>
    {#snippet children(text)}
      {const [inside, after, end] = $derived(text.split('\n'))}
      <div class={['home', { gone }]}>
        <span class="house" role="img" aria-label={gone && end === 'freed' ? 'The flat is gone' : 'The flat'}>{gone && end === 'freed' ? '🌱' : '🏠'}</span>
        <span class="people" aria-hidden="true">{gone ? '' : '🧑'.repeat(tenants)}</span>
      </div>
      <Text>Strong count: <strong>{gone ? after : inside}</strong>{gone ? '' : ` (${tenants} tenants and the variable that built the flat)`}</Text>
      {#if gone}
        <Alert tone={end === 'freed' ? 'success' : 'warning'} title={end === 'freed' ? 'The last key closed the flat' : 'Memory leak'}>
          {end === 'freed' ? 'The count reached zero and the memory was given back.' : 'The flat holds its tenants and the tenants hold the flat. Nobody outside can reach them, and the count never gets to zero.'}
        </Alert>
      {/if}
    {/snippet}
  </Outcome>
  <div><Button variant="outline" onclick={() => { gone = !gone; }}>{gone ? 'Move back in' : 'Everyone leaves'}</Button></div>
</div>

<style>
  .flat { display: grid; gap: 1.25rem; }
  .how { display: grid; gap: 0.5rem; }
  .home { display: flex; flex-wrap: wrap; align-items: end; gap: 1rem; min-block-size: 5rem; }
  .house { font-size: 4rem; line-height: 1; }
  .people { font-size: 2rem; line-height: 1; }
</style>
