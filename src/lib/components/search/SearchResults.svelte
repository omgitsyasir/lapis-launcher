<script lang="ts">
  import Library from 'lucide-svelte/icons/library';
  import Globe from 'lucide-svelte/icons/globe';
  import { hideInstalled, matchLocal } from '../../search-logic';
  import { library } from '../../stores/library.svelte';
  import { search } from '../../stores/search.svelte';
  import CandidateTile from './CandidateTile.svelte';
  import LocalResults from './LocalResults.svelte';
  import ProviderNotice from './ProviderNotice.svelte';
  import SectionHeading from './SectionHeading.svelte';

  let local = $derived(matchLocal(library.games, search.query));
  let found = $derived(search.results?.candidates ?? []);
  let shown = $derived(hideInstalled(found, library.games, search.hideInstalled));
</script>

<section aria-label="In your library">
  <SectionHeading icon={Library} title="In your library" />
  <LocalResults games={local} />
</section>

<section aria-label="From Steam" aria-busy={search.status === 'loading'}>
  <SectionHeading icon={Globe} title="From Steam" />
  {#if search.status === 'error' && search.error}
    <ProviderNotice error={search.error} onretry={() => search.retry()} />
  {:else if search.status === 'loading'}
    <div class="grid">
      {#each { length: 6 } as _, at (at)}<CandidateTile />{/each}
    </div>
  {:else if found.length === 0}
    <p class="muted">No games on Steam match “{search.query.trim()}”.</p>
  {:else if shown.length === 0}
    <p class="muted">All matches are already installed.</p>
  {:else}
    <div class="grid">
      {#each shown as candidate (candidate.canonicalId)}<CandidateTile {candidate} />{/each}
    </div>
  {/if}
</section>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9.5rem, 1fr));
    gap: 1rem;
  }

  p {
    margin: 0;
  }
</style>
