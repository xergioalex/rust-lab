<script lang="ts">
import Choices from '@kit/stage/Choices.svelte';
import Outcome from '@kit/stage/Outcome.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { Text } from 'texuli/typography';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
let pain = $state('fashion');
let cause = $state('unknown');
let tests = $state('some');
let team = $state('learning');
let today = $state('dynamic');
let moving = $state('moving');
const option = (value: string, label: string) => ({ value, label });
const TITLES: Record<string, string> = {
  no: 'No.',
  measure: 'Not yet. Measure first.',
  tests: 'Not yet. Write tests first.',
  piece: 'One piece.',
  new: 'Only the new code.',
  yes: 'Yes.',
};
$effect(() => program.run([pain, cause, tests, team, today, moving].join(' ')));
$effect(() => () => program.close());
</script>

<div class="page">
  <div class="questions">
    <div><Text weight="medium">What hurts today?</Text><Choices label="What hurts today?" bind:value={pain} options={[option('fashion', 'Nothing, but Rust is cool'), option('nothing', 'Nothing'), option('slow', 'It is slow'), option('memory', 'It uses too much memory'), option('crashes', 'It crashes')]} /></div>
    <div><Text weight="medium">Where does the time go?</Text><Choices label="Where does the time go?" bind:value={cause} options={[option('unknown', 'I have not measured'), option('computing', 'Computing'), option('waiting', 'Waiting for others')]} /></div>
    <div><Text weight="medium">Does it have tests?</Text><Choices label="Does it have tests?" bind:value={tests} options={[option('none', 'No'), option('some', 'Some'), option('independent', 'Many, from outside')]} /></div>
    <div><Text weight="medium">Who on the team knows Rust?</Text><Choices label="Who on the team knows Rust?" bind:value={team} options={[option('nobody', 'Nobody'), option('learning', 'We are learning'), option('fluent', 'Several people')]} /></div>
    <div><Text weight="medium">What is it written in?</Text><Choices label="What is it written in?" bind:value={today} options={[option('dynamic', 'Python, JavaScript, Ruby'), option('collected', 'Go, Java, C#'), option('unsafe', 'C or C++')]} /></div>
    <div><Text weight="medium">Does it change a lot?</Text><Choices label="Does it change a lot?" bind:value={moving} options={[option('moving', 'Every week'), option('quiet', 'Almost never')]} /></div>
  </div>
  <Outcome {program}>{#snippet children(output)}
    {const [verdict = '', reason = ''] = $derived(output.split('\n'))}
    <div class="verdict"><p>{TITLES[verdict] ?? 'I did not understand.'}</p><Text>{reason}</Text></div>
  {/snippet}</Outcome>
</div>

<style>
  .page { display: grid; align-items: start; gap: 2rem; min-inline-size: 0; grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr)); }
  .questions { display: grid; gap: 1.25rem; min-inline-size: 0; }
  .questions > div { display: grid; gap: 0.5rem; }
  .verdict { display: grid; gap: 0.75rem; padding: 1.5rem; border: 1px solid var(--tx-border); border-inline-start: 4px solid var(--tx-primary); border-radius: var(--tx-shape-radius-md); }
  p { margin: 0; font-size: clamp(1.75rem, 5vw, 2.75rem); font-weight: 700; line-height: 1.1; }
</style>
