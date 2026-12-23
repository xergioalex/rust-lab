<script lang="ts">
import { onMount } from 'svelte';
import { Badge } from 'texuli/badge';
import { Card, CardDescription, CardHeader, CardMedia, CardTitle } from 'texuli/card';
import { Field } from 'texuli/field';
import { Input } from 'texuli/input';
import { Heading, Text } from 'texuli/typography';
import Choices from './Choices.svelte';

interface Entry {
  slug: string;
  href: string;
  title: string;
  idea: string;
  kind: 'live' | 'recorded';
}
interface Props {
  wings: { slug: string; title: string; idea: string; demos: Entry[] }[];
}
let { wings }: Props = $props();

const kinds = [
  { value: 'all', label: 'All' },
  { value: 'live', label: 'Live' },
  { value: 'recorded', label: 'Recorded' },
] as const;
const themes = $derived([
  { value: 'all', label: 'Every theme' },
  ...wings.map((wing) => ({ value: wing.slug, label: wing.title })),
]);
let kind = $state<(typeof kinds)[number]['value']>('all');
let theme = $state('all');
let query = $state('');
/** The visitor can type before this component wakes up. */
const typed = globalThis.document?.querySelector<HTMLInputElement>('[data-search] input')?.value;
onMount(() => {
  if (typed) query = typed;
});
const plain = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const words = $derived(plain(query).split(/\s+/).filter(Boolean));
const shown = $derived(
  wings
    .filter((wing) => theme === 'all' || wing.slug === theme)
    .map((wing) => ({
      ...wing,
      demos: wing.demos.filter((demo) => {
        if (kind !== 'all' && demo.kind !== kind) return false;
        const text = plain(`${demo.title} ${demo.idea} ${demo.slug} ${wing.title}`);
        return words.every((word) => text.includes(word));
      }),
    }))
    .filter((wing) => wing.demos.length > 0),
);
const count = $derived(shown.reduce((sum, wing) => sum + wing.demos.length, 0));
</script>

<div class="search" data-search>
  <Field label="Search the demos">
    {#snippet children(control)}
      <Input {...control.props} type="search" bind:value={query} placeholder="ownership, unicode, fluid…" autocomplete="off" />
    {/snippet}
  </Field>
  <Choices label="Theme" bind:value={theme} options={themes} />
  <Choices label="Kind of demo" bind:value={kind} options={kinds} />
  <Text size="sm" tone="muted" role="status">{count === 1 ? '1 demo' : `${count} demos`}</Text>
</div>

{#each shown as wing (wing.slug)}
  <section aria-labelledby={`wing-${wing.slug}`}>
    <Heading level={2} id={`wing-${wing.slug}`}>{wing.title}</Heading>
    <Text tone="muted">{wing.idea}</Text>
    <ul>
      {#each wing.demos as demo (demo.slug)}
        <li>
          <Card href={demo.href}>
            <CardMedia class="picture" src={`/previews/${demo.slug}.jpg`} srcTrust="developer" />
            <CardHeader>
              <Badge variant={demo.kind === 'live' ? 'default' : 'outline'}>{demo.kind === 'live' ? 'Live' : 'Recorded'}</Badge>
              <CardTitle level={3}>{demo.title}</CardTitle>
              <CardDescription>{demo.idea}</CardDescription>
            </CardHeader>
          </Card>
        </li>
      {/each}
    </ul>
  </section>
{:else}
  <Text>No demo matches{query && ` “${query}”`}. Try a shorter word, or another theme.</Text>
{/each}

<style>
  .search { display: grid; gap: 1rem; margin-block: 1.5rem 0.5rem; }
  .search > :global(:first-child) { max-inline-size: 28rem; }
  section { margin-block-start: 2.5rem; }
  ul { list-style: none; margin: 1rem 0 0; padding: 0; display: grid; gap: 1rem; grid-template-columns: repeat(auto-fill, minmax(min(100%, 17rem), 1fr)); }
  li { display: grid; }
</style>
