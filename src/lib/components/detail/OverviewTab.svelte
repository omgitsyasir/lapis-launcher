<script lang="ts">
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import MetadataRefresh from './MetadataRefresh.svelte';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();

  const DECK = { verified: 'Verified', playable: 'Playable', unsupported: 'Unsupported' };
  const CONTROLLER = { full: 'Full support', partial: 'Partial support' };

  // What the engine says wins; store data only fills the gaps.
  let summary = $derived(game.summary || details?.shortDescription || '');
  let about = $derived(game.description || details?.about || '');
  let facts = $derived(
    [
      ['Developers', game.developer || details?.developers.join(', ')],
      ['Publishers', details?.publishers.join(', ')],
      ['Release date', details?.releaseDate],
      ['Genres', game.genre || details?.genres.join(', ')],
      ['Controller', details?.controllerSupport && CONTROLLER[details.controllerSupport]],
      ['Steam Deck', details?.deck && DECK[details.deck]],
      ['Build', details?.buildId],
    ].filter((fact): fact is [string, string] => !!fact[1]),
  );
</script>

<MetadataRefresh {game} />
<Card>
  <h2>About</h2>
  {#if summary && summary !== about}
    <p class="lead">{summary}</p>
  {/if}
  <p class="about">{about || summary || 'No description.'}</p>
</Card>
{#if facts.length || details?.features.length}
  <Card>
    <h2>Details</h2>
    <dl>
      {#each facts as [term, value] (term)}
        <dt class="muted">{term}</dt>
        <dd>{value}</dd>
      {/each}
    </dl>
    {#if details?.features.length}
      <ul aria-label="Features">
        {#each details.features as feature}
          <li><Pill>{feature}</Pill></li>
        {/each}
      </ul>
    {/if}
  </Card>
{/if}

<style>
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

  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.25rem 1rem;
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
    margin-top: 0.875rem;
  }
</style>
