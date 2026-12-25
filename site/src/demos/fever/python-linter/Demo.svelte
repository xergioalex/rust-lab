<script lang="ts">
import Outcome from '@kit/stage/Outcome.svelte';
import Problems from '@kit/stage/Problems.svelte';
import { Program } from '@kit/stage/program.svelte.ts';
import type { DemoProps } from '@kit/stage/types.ts';
import { untrack } from 'svelte';
import { Button } from 'texuli/button';
import { Field } from 'texuli/field';
import { Textarea } from 'texuli/input';

let { wasm }: DemoProps = $props();
const program = new Program(() => wasm);
const fixer = new Program(() => wasm);
let source = $state(`import os, sys
from typing import List, Optional

def add(item, items=[]):
    items.append(item)
    return items

def find(users: List[dict], name) -> Optional[dict]:
    for user in users:
        if user.get("name") == None:
            continue
        if user["name"] == name:
            return user
    try:
        print("Nobody called %s" % name)
    except:
        pass
    return None

print(add("arepa"), file=sys.stderr)
`);
$effect(() => program.run(`check\n${source}`));
let asked = $state('');
function fix() {
  asked = source;
  fixer.run(`fix\n${source}`);
}
// The answer replaces the code only if nobody has typed in the meantime.
$effect(() => {
  const fixed = fixer.text;
  if (fixed && asked && untrack(() => source) === asked) {
    source = fixed;
    asked = '';
  }
});
$effect(() => () => fixer.close());
const read = (output: string) =>
  output
    .split('\n')
    .filter(Boolean)
    .map((text) => {
      const [line = '1', column = '1', rule = '', fixable = '', message = ''] = text.split('\t');
      return { line: Number(line), column: Number(column), rule, message, fix: fixable === 'fix' };
    });
$effect(() => () => program.close());
</script>

<div class="page">
  <div class="code">
    <Field label="Python">{#snippet children(control)}<Textarea {...control.props} bind:value={source} rows={20} spellcheck={false} />{/snippet}</Field>
    <div><Button onclick={fix}>Apply the safe fixes</Button></div>
  </div>
  <Outcome {program}>{#snippet children(output)}
    <div class="answer"><Problems {source} problems={read(output)} /></div>
  {/snippet}</Outcome>
</div>

<style>
  .page { display: grid; align-items: start; gap: 1.25rem; min-inline-size: 0; grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr)); } .code :global(textarea) { font-family: var(--tx-type-code-family); font-size: 0.8125rem; line-height: 1.6; white-space: pre; overflow-x: auto; }
  .code, .answer { display: grid; gap: 1rem; min-inline-size: 0; }
</style>
