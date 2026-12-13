<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { moveLink } from '../../edit-fields';
  import type { EditDraft } from '../../edit-logic';
  import { MAX_LINKS } from '../../user-types';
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
    <span class="muted">A game can have {MAX_LINKS} links at most.</span>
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
    <li class="muted">No links yet.</li>
  {/each}
</ul>

<style>
  .head {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-bottom: 0.75rem;
  }

  ul {
    display: grid;
    gap: 0.5rem;
  }
</style>
