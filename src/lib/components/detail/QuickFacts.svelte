<script lang="ts">
  import type { GameView } from '../../game';
  import { uniqueLabels } from '../../labels';
  import type { GameDetails } from '../../media-types';
  import Pill from '../ui/Pill.svelte';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();

  const DECK = { verified: 'Verified', playable: 'Playable', unsupported: 'Unsupported' };
  const CONTROLLER = { full: 'Full support', partial: 'Partial support' };

  // What the engine says wins; store data only fills the gaps.
  let facts = $derived(
    [
      ['Developer', game.developer || details?.developers.join(', ')],
      ['Publisher', details?.publishers.join(', ')],
      ['Release date', details?.releaseDate],
      ['Controller', details?.controllerSupport && CONTROLLER[details.controllerSupport]],
      ['Steam Deck', details?.deck && DECK[details.deck]],
      ['Build', details?.buildId],
    ].filter((fact): fact is [string, string] => !!fact[1]),
  );
  let genres = $derived(uniqueLabels(game.genre ? game.genre.split(', ') : (details?.genres ?? [])));
  let features = $derived(uniqueLabels(details?.features ?? []));
  let steamId = $derived(/^steam:(\d+)$/.exec(game.canonicalId)?.[1] ?? null);
  let website = $derived(details?.website ?? null);
</script>

{#if facts.length}
  <dl>
    {#each facts as [term, value] (term)}
      <dt class="muted">{term}</dt>
      <dd>{value}</dd>
    {/each}
  </dl>
{/if}
{#if genres.length}
  <ul aria-label="Genres">
    {#each genres as genre (genre.toLocaleLowerCase())}
      <li><Pill>{genre}</Pill></li>
    {/each}
  </ul>
{/if}
{#if features.length}
  <ul aria-label="Features">
    {#each features as feature (feature.toLocaleLowerCase())}
      <li><Pill>{feature}</Pill></li>
    {/each}
  </ul>
{/if}
{#if steamId || website}
  <p class="links">
    {#if steamId}
      <a href="https://store.steampowered.com/app/{steamId}" target="_blank" rel="noreferrer">Steam store page</a>
    {/if}
    {#if website}
      <a href={website} target="_blank" rel="noreferrer">Website</a>
    {/if}
  </p>
{/if}

<style>
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.25rem 1rem;
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
    margin-top: 0.625rem;
  }

  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem 1rem;
    margin-top: 0.75rem;
  }

  a {
    color: var(--accent);
  }
</style>
