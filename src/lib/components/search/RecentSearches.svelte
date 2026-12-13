<script lang="ts">
  import History from 'lucide-svelte/icons/history';
  import Search from 'lucide-svelte/icons/search';
  import X from 'lucide-svelte/icons/x';
  import { search } from '../../stores/search.svelte';
  import Button from '../ui/Button.svelte';
  import SectionHeading from './SectionHeading.svelte';
</script>

<section aria-label="Recent searches">
  <SectionHeading icon={History} title="Recent searches">
    {#snippet trailing()}
      <Button variant="ghost" size="sm" onclick={() => search.clearRecent()}>Clear</Button>
    {/snippet}
  </SectionHeading>
  <ul>
    {#each search.recent as query (query)}
      <li class="chip">
        <button type="button" class="run" onclick={() => search.setQuery(query)}>
          <Search size="0.875rem" strokeWidth={1.5} aria-hidden="true" />
          {query}
        </button>
        <button type="button" class="remove" aria-label="Remove {query}" onclick={() => search.removeRecent(query)}>
          <X size="0.875rem" strokeWidth={1.5} aria-hidden="true" />
        </button>
      </li>
    {/each}
  </ul>
</section>

<style>
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    border: 1px solid var(--border-subtle);
    border-radius: 999px;
    background: var(--bg-surface);
  }

  .chip:hover {
    background: var(--bg-hover);
  }

  .run,
  .remove {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    border-radius: 999px;
    color: var(--text-secondary);
  }

  .run {
    padding: 0.375rem 0.25rem 0.375rem 0.75rem;
  }

  .remove {
    padding: 0.375rem 0.625rem 0.375rem 0.25rem;
  }

  .remove:hover {
    color: var(--text-primary);
  }
</style>
