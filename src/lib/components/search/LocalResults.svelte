<script lang="ts">
  import { GAME_STATUS } from '../../status';
  import type { GameView } from '../../game';
  import { search } from '../../stores/search.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Cover from '../library/Cover.svelte';
  import Pill from '../ui/Pill.svelte';

  let { games }: { games: GameView[] } = $props();

  function open(game: GameView): void {
    search.commit();
    ui.go({ kind: 'game', id: game.id });
  }
</script>

{#if games.length}
  <ul>
    {#each games as game (game.id)}
      <li>
        <button type="button" class="row" onclick={() => open(game)}>
          <span class="thumb"><Cover title={game.title} cover={game.cover} header={game.header} /></span>
          <span class="title">{game.title}</span>
          <Pill tone={GAME_STATUS[game.state].tone}>{GAME_STATUS[game.state].label}</Pill>
        </button>
      </li>
    {/each}
  </ul>
{:else}
  <p class="muted">No library games match.</p>
{/if}

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(16rem, 1fr));
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    width: 100%;
    padding: 0.375rem 0.625rem 0.375rem 0.375rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
    text-align: left;
  }

  .row:hover {
    border-color: var(--border-strong);
    background: var(--bg-hover);
  }

  .thumb {
    flex-shrink: 0;
    width: 2.25rem;
    overflow: hidden;
    border-radius: calc(var(--radius-base) * 0.5);
  }

  .title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    margin: 0;
  }
</style>
