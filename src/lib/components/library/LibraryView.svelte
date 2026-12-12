<script lang="ts">
  import { library } from '../../stores/library.svelte';
  import { ui, type Filter, type Section, type Sort } from '../../stores/ui.svelte';
  import type { Game } from '../../types';
  import Button from '../ui/Button.svelte';
  import GameTile from './GameTile.svelte';

  let { section }: { section: Section } = $props();

  const TITLES: Record<Section, string> = { recent: 'Recent', all: 'All Games', installed: 'Installed' };
  const isInstalled = (game: Game) => game.state === 'installed' || game.state === 'running';
  const FILTERS: Record<Filter, (game: Game) => boolean> = {
    any: () => true,
    installed: isInstalled,
    not_installed: (game) => game.state === 'not_installed',
    attention: (game) => game.state === 'queued' || game.state === 'failed',
  };
  const byRecent = (a: Game, b: Game) => (b.lastPlayed ?? '').localeCompare(a.lastPlayed ?? '');
  const byTitle = (a: Game, b: Game) => a.title.localeCompare(b.title);
  const SORTS: Record<Exclude<Sort, 'default'>, (a: Game, b: Game) => number> = {
    title: byTitle,
    playtime: (a, b) => b.playtimeMinutes - a.playtimeMinutes,
    recent: byRecent,
  };

  let games = $derived.by(() => {
    const query = ui.search.trim().toLowerCase();
    const inSection = library.games.filter((game) => {
      if (section === 'installed') return isInstalled(game);
      if (section === 'recent') return game.lastPlayed !== null;
      return true;
    });
    const fallback = section === 'recent' ? byRecent : byTitle;
    return inSection
      .filter(FILTERS[ui.filter])
      .filter((game) => `${game.title} ${game.developer} ${game.genre}`.toLowerCase().includes(query))
      .sort(ui.sort === 'default' ? fallback : SORTS[ui.sort]);
  });

  let grid = $state<HTMLElement>();

  function onkeydown(event: KeyboardEvent): void {
    const tiles = [...(grid?.querySelectorAll<HTMLButtonElement>('[data-tile]') ?? [])];
    const index = tiles.indexOf(event.currentTarget as HTMLButtonElement);
    // Column count is however many tiles share the first row.
    const columns = tiles.filter((tile) => tile.offsetTop === tiles[0]?.offsetTop).length;
    const target = {
      ArrowLeft: index - 1,
      ArrowRight: index + 1,
      ArrowUp: index - columns,
      ArrowDown: index + columns,
      Home: 0,
      End: tiles.length - 1,
    }[event.key];
    if (target === undefined) return;
    event.preventDefault();
    tiles[target]?.focus();
  }

  function clearFilters(): void {
    ui.search = '';
    ui.filter = 'any';
  }
</script>

<h1>{TITLES[section]}</h1>

{#if games.length}
  <ul bind:this={grid}>
    {#each games as game (game.id)}
      <li>
        <GameTile {game} {onkeydown} onopen={() => ui.go({ kind: 'game', id: game.id })} />
      </li>
    {/each}
  </ul>
{:else}
  <div class="empty">
    <p class="muted">No games match this view.</p>
    <Button onclick={clearFilters}>Clear search and filter</Button>
  </div>
{/if}

<style>
  h1 {
    margin-bottom: 1rem;
  }

  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9.5rem, 1fr));
    gap: 1rem;
  }

  li {
    min-width: 0;
  }

  .empty {
    display: grid;
    justify-items: center;
    gap: 0.75rem;
    padding: 3rem 1rem;
  }
</style>
