<script lang="ts">
  import type { CompareRow, Side } from '../../friend-compare';
  import { formatSeconds } from '../../friend-compare';
  import { friendErrorText } from '../../friend-errors';
  import type { FriendRow } from '../../friend-rows';
  import { friendView } from '../../stores/friend-view.svelte';
  import { library } from '../../stores/library.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import ProgressBar from '../patterns/ProgressBar.svelte';
  import Skeleton from '../patterns/Skeleton.svelte';

  let { row }: { row: FriendRow } = $props();
  const compare = $derived(friendView.compare);

  const coverOf = (canonicalId: string): string | null =>
    library.games.find((game) => game.canonicalId === canonicalId)?.cover ?? null;
</script>

{#snippet achievements(side: Side, who: string, game: string)}
  {#if side.total === null || side.unlocked === null}
    <span class="muted">No data</span>
  {:else}
    <span>{side.unlocked} of {side.total} ({side.percent}%)</span>
    <ProgressBar value={(side.percent ?? 0) / 100} label="{who} achievements in {game}" />
  {/if}
{/snippet}

{#snippet rare(item: CompareRow)}
  {#if item.rare.length > 0}
    <tr class="rare">
      <td colspan="5">
        <p class="hint">Rare unlocks in {item.name}</p>
        <ul>
          {#each item.rare as unlock (unlock.id)}
            <li>
              {unlock.name}, {unlock.percent}% of players
              {#if unlock.mineHas === true}<span class="muted">, you have it</span>{/if}
              {#if unlock.mineHas === false}<span class="muted">, you do not have it</span>{/if}
            </li>
          {/each}
        </ul>
      </td>
    </tr>
  {/if}
{/snippet}

{#if friendView.statsError}
  <Notice tone="error">{friendErrorText(friendView.statsError)}</Notice>
{/if}
{#if !compare}
  <Skeleton height="6rem" />
{:else if compare.state === 'theyShareNoStats'}
  <EmptyState text="No stats from {row.label} yet." hint="They may have turned off sharing their stats." />
{:else if compare.state === 'noSharedGames'}
  <EmptyState text="You do not have games in common yet." />
{:else}
  <div class="scroll">
    <table>
      <caption class="sr-only">Playtime and achievements, you and {row.label}</caption>
      <thead>
        <tr>
          <th scope="col">Game</th>
          <th scope="col">Your time</th>
          <th scope="col">Their time</th>
          <th scope="col">Your achievements</th>
          <th scope="col">Their achievements</th>
        </tr>
      </thead>
      <tbody>
        {#each compare.rows as item (item.canonicalId)}
          {@const cover = coverOf(item.canonicalId)}
          <tr>
            <th scope="row" class="game">
              {#if cover}<img src={cover} alt="" />{/if}
              <span>{item.name}</span>
            </th>
            <td>
              {formatSeconds(item.mine.seconds)}
              {#if item.lead === 'me'}<span class="lead">More time</span>{/if}
            </td>
            <td>
              {formatSeconds(item.theirs.seconds)}
              {#if item.lead === 'them'}<span class="lead">More time</span>{/if}
            </td>
            <td class="ach">{@render achievements(item.mine, 'Your', item.name)}</td>
            <td class="ach">{@render achievements(item.theirs, 'Their', item.name)}</td>
          </tr>
          {@render rare(item)}
        {/each}
      </tbody>
    </table>
  </div>
{/if}

<style>
  .scroll {
    max-height: 22rem;
    overflow: auto;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }

  th,
  td {
    padding: var(--space-2);
    border-top: 1px solid var(--border-subtle);
    text-align: left;
    vertical-align: top;
  }

  thead th {
    position: sticky;
    top: 0;
    background: var(--bg-elevated);
    color: var(--text-muted);
    font-weight: 500;
  }

  .game {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-weight: 600;
  }

  .game img {
    width: 1.5rem;
    height: 2.25rem;
    border-radius: 0.25rem;
    object-fit: cover;
  }

  .lead {
    display: block;
    color: var(--accent);
    font-size: var(--text-xs);
    font-weight: 600;
  }

  .ach {
    min-width: 7rem;
  }

  .rare td {
    border-top: 0;
    padding-top: 0;
  }

  .rare p {
    margin: 0;
  }

  .rare ul {
    padding-left: var(--space-3);
    list-style: disc;
  }
</style>
