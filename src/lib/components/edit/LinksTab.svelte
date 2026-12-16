<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { moveLink } from '../../edit-fields';
  import type { EditDraft } from '../../edit-logic';
  import { MAX_LINKS } from '../../user-types';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Button from '../ui/Button.svelte';
  import LinkRow from './LinkRow.svelte';

  let { draft = $bindable() }: { draft: EditDraft } = $props();

  let full = $derived(draft.details.links.length >= MAX_LINKS);
</script>

<div class="head">
  <Button
    icon={Plus}
    disabled={full}
    onclick={() => draft.details.links.push({ label: '', url: '' })}
  >
    Add link
  </Button>
  {#if full}
    <span class="hint">A game can have {MAX_LINKS} links at most.</span>
  {/if}
</div>
<ul>
  {#each draft.details.links as _, index (index)}
    <LinkRow
      bind:link={draft.details.links[index]}
      {index}
      count={draft.details.links.length}
      onmove={(by) => (draft.details.links = moveLink(draft.details.links, index, by))}
      onremove={() => draft.details.links.splice(index, 1)}
    />
  {:else}
    <EmptyState as="li" text="No links yet." />
  {/each}
</ul>

<style>
  .head {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }

  ul {
    display: grid;
    gap: var(--space-2);
  }
</style>
