<script lang="ts">
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import { details as store } from '../../stores/details.svelte';
  import AboutCard from './AboutCard.svelte';
  import AtAGlance from './AtAGlance.svelte';
  import RecentActivity from './RecentActivity.svelte';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();

  // The store answers once, even with nothing: until then the details are still loading.
  let loading = $derived(!store.cache.has(game.canonicalId));
</script>

<div class="frame">
  <div class="overview">
    <div class="main">
      <AboutCard {game} {details} {loading} />
      <RecentActivity {game} />
    </div>
    <AtAGlance {game} {details} {loading} />
  </div>
</div>

<style>
  /* The overview, not the window, decides: the rail and the drawer both take width. */
  .frame {
    container: overview / inline-size;
  }

  .overview {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 23rem;
    gap: var(--space-4);
    align-items: start;
  }

  .main {
    display: grid;
    gap: var(--space-4);
    min-width: 0;
  }

  @container overview (max-width: 52rem) {
    .overview {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
