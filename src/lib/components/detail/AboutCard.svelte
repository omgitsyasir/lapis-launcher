<script lang="ts">
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Skeleton from '../patterns/Skeleton.svelte';
  import Card from '../ui/Card.svelte';
  import CardLabel from './CardLabel.svelte';
  import Lightbox from './Lightbox.svelte';

  type Props = { game: GameView; details: GameDetails | null; loading: boolean };

  let { game, details, loading }: Props = $props();

  const STRIP = 4;

  // What the engine says wins; store data only fills the gaps.
  let summary = $derived(game.summary || details?.shortDescription || '');
  let about = $derived(game.description || details?.about || '');
  let shots = $derived(details?.screenshots ?? []);
  let lightbox = $state<number | null>(null);
</script>

<Card aria-label="About">
  <CardLabel text="About" />
  {#if loading && !summary && !about}
    <div class="loading" aria-hidden="true">
      <Skeleton text />
      <Skeleton text />
      <Skeleton text width="60%" />
    </div>
  {:else}
    {#if summary && summary !== about}
      <p class="lead">{summary}</p>
    {/if}
    {#if about || summary}
      <p class="text">{about || summary}</p>
    {:else}
      <EmptyState text="No description." />
    {/if}
  {/if}
  {#if shots.length}
    <ul class="shots" aria-label="Screenshots">
      {#each shots.slice(0, STRIP) as shot, at (at)}
        {@const more = at === STRIP - 1 ? shots.length - STRIP : 0}
        <li>
          <button type="button" aria-label="Open screenshot {at + 1} full size" onclick={() => (lightbox = at)}>
            <img src={shot.thumb} alt="" loading="lazy" />
            {#if more > 0}<span class="more" aria-hidden="true">+{more}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</Card>
{#if lightbox !== null}
  <Lightbox shots={details?.screenshots ?? []} start={lightbox} onclose={() => (lightbox = null)} />
{/if}

<style>
  .loading {
    display: grid;
    gap: var(--space-2);
  }

  .lead {
    margin-bottom: var(--space-3);
    font-weight: 600;
  }

  .text {
    max-width: 48rem;
    color: var(--text-secondary);
    line-height: 1.6;
    white-space: pre-line;
  }

  .shots {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--space-3);
    margin-top: var(--space-4);
  }

  button {
    position: relative;
    display: block;
    width: 100%;
    aspect-ratio: 16 / 9;
    overflow: hidden;
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
    background: var(--bg-canvas);
    cursor: zoom-in;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .more {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: var(--scrim);
    color: var(--text-primary);
    font-weight: 650;
  }
</style>
