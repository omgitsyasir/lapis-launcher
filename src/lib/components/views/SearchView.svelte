<script lang="ts">
  import { ui } from '../../stores/ui.svelte';

  let input = $state<HTMLInputElement>();
  let query = $state('');

  // Focus on mount and whenever Ctrl+K bumps the counter.
  $effect(() => {
    void ui.searchFocus;
    input?.focus();
  });
</script>

<h1>Search</h1>
<div class="row">
  <input
    bind:this={input}
    bind:value={query}
    type="search"
    aria-label="Search"
    placeholder="Search games, extensions, friends…"
  />
  <kbd class="mono">Ctrl+K</kbd>
</div>
<p class="muted">Full search arrives in a later update.</p>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    max-width: 40rem;
  }

  input {
    flex: 1;
    min-width: 0;
  }

  kbd {
    padding: 0.125rem 0.5rem;
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
    background: var(--bg-surface);
    color: var(--text-muted);
    font-size: 0.75rem;
  }
</style>
