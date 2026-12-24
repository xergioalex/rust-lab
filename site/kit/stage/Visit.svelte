<script lang="ts">
import { onMount } from 'svelte';
import { Button } from 'texuli/button';
import { Link, Text } from 'texuli/typography';

interface Step {
  name: string;
  place: number;
  total: number;
  next?: { href: string; title: string };
}
interface Props {
  /** This demo inside each visit, by the name that the address uses. */
  steps: Record<string, Step>;
}
let { steps }: Props = $props();
let step = $state.raw<Step>();
onMount(() => {
  const name = new URLSearchParams(location.search).get('visit') ?? '';
  if (Object.hasOwn(steps, name)) step = steps[name];
});
</script>

{#if step}
  <aside aria-label="Your visit">
    <Text>{step.name}: stop {step.place} of {step.total}</Text>
    {#if step.next}
      <Button href={step.next.href}>Next: {step.next.title} →</Button>
    {:else}
      <Text>That was the last one. <Link href="/demos/">Follow what you like</Link>, or <Link href="/learn/">learn to write it</Link>.</Text>
    {/if}
  </aside>
{/if}

<style>
  aside { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem 1.5rem; margin-block-start: 1rem; padding: 0.75rem 1.25rem; border: 1px solid var(--tx-primary); border-radius: var(--tx-shape-radius-lg); }
</style>
