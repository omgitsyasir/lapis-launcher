<script lang="ts">
  import type { GameView } from '../../game';
  import { mediaItems } from '../../carousel-logic';
  import type { GameDetails } from '../../media-types';
  import Card from '../ui/Card.svelte';
  import CompatCard from './CompatCard.svelte';
  import MediaCarousel from './MediaCarousel.svelte';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();

  // What the engine says wins; store data only fills the gaps.
  let summary = $derived(game.summary || details?.shortDescription || '');
  let about = $derived(game.description || details?.about || '');
  let hasMedia = $derived(!!details && mediaItems(details).length > 0);
</script>

<div class="overview">
  <div class={['top', !hasMedia && 'single']}>
    {#if details && hasMedia}
      <MediaCarousel {details} />
    {/if}
    <CompatCard {game} {details} />
  </div>
  <Card>
    <h2>Description</h2>
    {#if summary && summary !== about}
      <p class="lead">{summary}</p>
    {/if}
    <p class="about">{about || summary || 'No description.'}</p>
  </Card>
</div>

<style>
  /* The overview, not the window, decides: the rail and the drawer both take width. */
  .overview {
    display: grid;
    gap: 1rem;
    container: overview / inline-size;
  }

  .top {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(18rem, 2fr);
    gap: 1rem;
    align-items: start;
  }

  .single {
    grid-template-columns: minmax(0, 1fr);
  }

  @container overview (max-width: 52rem) {
    .top {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  h2 {
    margin-bottom: 0.5rem;
  }

  .lead {
    margin-bottom: 0.75rem;
    font-weight: 600;
  }

  .about {
    max-width: 48rem;
    white-space: pre-line;
  }
</style>
