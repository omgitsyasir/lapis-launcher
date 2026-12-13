<script lang="ts">
  import Search from 'lucide-svelte/icons/search';
  import X from 'lucide-svelte/icons/x';
  import { search } from '../../stores/search.svelte';
  import { ui } from '../../stores/ui.svelte';

  let input = $state<HTMLInputElement>();

  // Focus on mount and whenever Ctrl+K bumps the counter.
  $effect(() => {
    void ui.searchFocus;
    input?.focus();
  });

  function keydown(event: KeyboardEvent): void {
    if (event.key === 'Enter') search.commit();
    if (event.key === 'Escape') {
      if (search.query) search.setQuery('');
      else input?.blur();
    }
  }
</script>

<div class="field">
  <Search size="1.25rem" strokeWidth={1.5} aria-hidden="true" />
  <input
    bind:this={input}
    value={search.query}
    oninput={(event) => search.setQuery(event.currentTarget.value)}
    onkeydown={keydown}
    type="text"
    role="searchbox"
    aria-label="Search games"
    placeholder="Search for games"
    autocomplete="off"
    spellcheck="false"
  />
  {#if search.query}
    <button type="button" class="clear" aria-label="Clear search" onclick={() => { search.setQuery(''); input?.focus(); }}>
      <X size="1rem" strokeWidth={1.5} aria-hidden="true" />
    </button>
  {/if}
  <kbd class="mono">Ctrl+K</kbd>
</div>

<style>
  .field {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    max-width: 48rem;
    padding: 0 1rem;
    border: 1px solid var(--border-subtle);
    border-radius: 999px;
    background: var(--bg-surface);
    color: var(--text-muted);
  }

  .field:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  input {
    flex: 1;
    min-width: 0;
    min-height: 3rem;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--text-primary);
    font-size: 1rem;
  }

  .clear {
    display: grid;
    place-items: center;
    padding: 0.25rem;
    border-radius: 999px;
    color: var(--text-secondary);
  }

  .clear:hover {
    background: var(--bg-hover);
  }

  kbd {
    padding: 0.125rem 0.5rem;
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
    background: var(--bg-canvas);
    font-size: 0.75rem;
  }
</style>
