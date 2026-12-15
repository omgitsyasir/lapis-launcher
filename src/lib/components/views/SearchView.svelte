<script lang="ts">
  import { search } from '../../stores/search.svelte';
  import ProviderPicker from '../search/ProviderPicker.svelte';
  import GamePreview from '../search/GamePreview.svelte';
  import DiscoverGrid from '../search/DiscoverGrid.svelte';
  import RecentSearches from '../search/RecentSearches.svelte';
  import SearchField from '../search/SearchField.svelte';
  import SearchResults from '../search/SearchResults.svelte';
  import TagGames from '../search/TagGames.svelte';
  import Toggle from '../ui/Toggle.svelte';

  let searching = $derived(search.query.trim() !== '');
</script>

<div class="page">
  <h1>Search</h1>
  <SearchField />
  <ProviderPicker />
  <div class="toolbar">
    <Toggle
      checked={search.hideInstalled}
      label="Hide already installed games"
      onchange={(on) => search.setHideInstalled(on)}
    />
    <span>Hide already installed games</span>
  </div>
  {#if search.recent.length}<RecentSearches />{/if}
  {#if searching}
    <SearchResults />
  {:else if search.tag}
    <TagGames />
  {:else}
    <DiscoverGrid />
  {/if}
</div>
<GamePreview />

<style>
  .page {
    display: grid;
    gap: 1.25rem;
  }

  h1 {
    margin: 0;
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    color: var(--text-secondary);
  }
</style>
