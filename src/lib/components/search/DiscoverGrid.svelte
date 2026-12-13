<script lang="ts">
  import Shapes from 'lucide-svelte/icons/shapes';
  import Smile from 'lucide-svelte/icons/smile';
  import { search } from '../../stores/search.svelte';
  import GenreCard from './GenreCard.svelte';
  import MoodCard from './MoodCard.svelte';
  import ProviderNotice from './ProviderNotice.svelte';
  import SectionHeading from './SectionHeading.svelte';

  $effect(() => {
    void search.loadCatalog();
  });

  function retry(): void {
    void search.loadCatalog();
  }
</script>

{#if search.catalogError}
  <ProviderNotice error={search.catalogError} onretry={retry} />
{:else if search.catalog}
  {#each search.catalog.groups as group (group.id)}
    <section aria-label={group.title}>
      <SectionHeading icon={group.kind === 'mood' ? Smile : Shapes} title={group.title} />
      <div class={['grid', group.kind === 'mood' ? 'mood' : 'genre']}>
        {#each group.tags as tag (tag.id)}
          {#if group.kind === 'mood'}<MoodCard {tag} />{:else}<GenreCard {tag} />{/if}
        {/each}
      </div>
    </section>
  {/each}
{:else}
  <div class="grid mood" aria-busy="true">
    {#each { length: 6 } as _, at (at)}<div class="skeleton"></div>{/each}
  </div>
{/if}

<style>
  .grid {
    display: grid;
    gap: 0.75rem;
  }

  .mood {
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
  }

  .genre {
    grid-template-columns: repeat(auto-fill, minmax(12rem, 1fr));
  }

  section + section {
    margin-top: 1.5rem;
  }

  .skeleton {
    min-height: 7.5rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
    animation: pulse 1.2s ease-in-out infinite;
  }

  @keyframes pulse {
    50% {
      opacity: 0.5;
    }
  }
</style>
