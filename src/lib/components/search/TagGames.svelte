<script lang="ts">
  import ArrowLeft from 'lucide-svelte/icons/arrow-left';
  import { hideInstalled } from '../../search-logic';
  import { library } from '../../stores/library.svelte';
  import { search } from '../../stores/search.svelte';
  import Button from '../ui/Button.svelte';
  import CandidateTile from './CandidateTile.svelte';
  import ProviderNotice from './ProviderNotice.svelte';

  let tag = $derived(search.tag);
  let found = $derived(search.tagResult?.candidates ?? []);
  let shown = $derived(hideInstalled(found, library.games, search.hideInstalled));
</script>

{#if tag}
  <section aria-label={tag.name} aria-busy={search.tagStatus === 'loading'}>
    <header>
      <Button variant="ghost" icon={ArrowLeft} onclick={() => search.closeTag()}>Back</Button>
      <h2>{tag.name}</h2>
      {#if tag.gameCount !== null}
        <span class="mono muted">{tag.gameCount.toLocaleString()} games</span>
      {/if}
    </header>
    {#if search.tagStatus === 'error' && search.tagError}
      <ProviderNotice error={search.tagError} onretry={() => void search.openTag(tag)} />
    {:else if search.tagStatus === 'loading'}
      <div class="grid">
        {#each { length: 8 } as _, at (at)}<CandidateTile />{/each}
      </div>
    {:else if found.length === 0}
      <p class="muted">No games found for this tag.</p>
    {:else if shown.length === 0}
      <p class="muted">All matches are already installed.</p>
    {:else}
      <div class="grid">
        {#each shown as candidate (candidate.canonicalId)}<CandidateTile {candidate} />{/each}
      </div>
    {/if}
  </section>
{/if}

<style>
  header {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-bottom: 1rem;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9.5rem, 1fr));
    gap: 1rem;
  }

  p {
    margin: 0;
  }
</style>
