<script lang="ts">
  import Clock from 'lucide-svelte/icons/clock';
  import EyeOff from 'lucide-svelte/icons/eye-off';
  import HardDrive from 'lucide-svelte/icons/hard-drive';
  import Library from 'lucide-svelte/icons/library';
  import type { GameView } from '../../game';
  import { allHidden } from '../../library-empty';
  import { ENTRANCE_WINDOW_MS, entranceKey, staggerStep } from '../../stagger';
  import { library } from '../../stores/library.svelte';
  import { setupFlow } from '../../stores/setup-flow.svelte';
  import { ui, type Filter, type Section, type Sort } from '../../stores/ui.svelte';
  import Plus from 'lucide-svelte/icons/plus';
  import Button from '../ui/Button.svelte';
  import EmptyLibrary from './EmptyLibrary.svelte';
  import GameTile from './GameTile.svelte';

  let { section }: { section: Section } = $props();

  const TITLES: Record<Section, string> = { recent: 'Recent', all: 'Library', installed: 'Installed' };
  const isInstalled = (game: GameView) => game.state === 'Installed' || game.state === 'Running' || game.state === 'Suspended';
  const FILTERS: Record<Filter, (game: GameView) => boolean> = {
    any: () => true,
    installed: isInstalled,
    not_installed: (game) => game.state === 'Catalog' || game.state === 'Available',
    attention: (game) => ['Queued', 'Transferring', 'Staged', 'Broken'].includes(game.state),
    favorites: (game) => game.favorite,
  };
  const EMPTY: Record<Section, { icon: typeof Clock; heading: string; text: string }> = {
    all: {
      icon: Library,
      heading: 'Your library is empty',
      text: 'Games appear here once something installs them.',
    },
    recent: { icon: Clock, heading: 'Nothing played yet', text: 'Games you play show up here.' },
    installed: {
      icon: HardDrive,
      heading: 'Nothing installed',
      text: 'Installed games are listed here.',
    },
  };
  const byRecent = (a: GameView, b: GameView) => (b.lastPlayed ?? '').localeCompare(a.lastPlayed ?? '');
  const byTitle = (a: GameView, b: GameView) => a.sortTitle.localeCompare(b.sortTitle);
  // Favorites first, then by sorting name.
  const byFavorite = (a: GameView, b: GameView) => Number(b.favorite) - Number(a.favorite) || byTitle(a, b);
  const SORTS: Record<Exclude<Sort, 'default'>, (a: GameView, b: GameView) => number> = {
    title: byTitle,
    playtime: (a, b) => b.playtimeMinutes - a.playtimeMinutes,
    recent: byRecent,
  };

  let inSection = $derived(
    library.games.filter((game) => {
      if (game.hidden && !ui.showHidden) return false;
      if (section === 'installed') return isInstalled(game);
      if (section === 'recent') return game.lastPlayed !== null;
      return true;
    }),
  );
  let games = $derived.by(() => {
    const query = ui.search.trim().toLowerCase();
    const fallback = section === 'recent' ? byRecent : byFavorite;
    return inSection
      .filter(FILTERS[ui.filter])
      .filter((game) => `${game.title} ${game.developer} ${game.genre}`.toLowerCase().includes(query))
      .sort(ui.sort === 'default' ? fallback : SORTS[ui.sort]);
  });

  let grid = $state<HTMLElement>();

  // The entrance plays once per view, filter or sort; scrolling and data refreshes keep it quiet.
  let key = $derived(entranceKey({ section, filter: ui.filter, sort: ui.sort }));
  let settled = $state<string | null>(null);
  let entering = $derived(settled !== key);
  // The cards present when this entrance began; a later refresh does not animate new ones in.
  let entranceIds = new Set<string>();
  let entranceKeyNow = '';
  function inEntrance(id: string): boolean {
    if (entranceKeyNow !== key) {
      entranceKeyNow = key;
      entranceIds = new Set(games.map((game) => game.id));
    }
    return entranceIds.has(id);
  }
  $effect(() => {
    const current = key;
    const timer = setTimeout(() => (settled = current), ENTRANCE_WINDOW_MS);
    return () => clearTimeout(timer);
  });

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

<header>
  <h1>{TITLES[section]}</h1>
  <Button icon={Plus} onclick={() => void setupFlow.open(null, 'add')}>Add game</Button>
</header>

{#if games.length}
  {#key key}
    <ul bind:this={grid}>
      {#each games as game, index (game.id)}
        {@const step = entering && inEntrance(game.id) ? staggerStep(index) : null}
        <li class:rise={step !== null} style:--step={step}>
          <GameTile {game} {onkeydown} onopen={() => ui.go({ kind: 'game', id: game.id })} />
        </li>
      {/each}
    </ul>
  {/key}
{:else if inSection.length === 0 && allHidden(library.games, ui.showHidden)}
  <EmptyLibrary
    icon={EyeOff}
    heading="All games are hidden"
    text="Hidden games are left out of the library."
  />
  <div class="empty"><Button onclick={() => (ui.showHidden = true)}>Show hidden games</Button></div>
{:else if inSection.length === 0}
  <EmptyLibrary {...EMPTY[library.games.length === 0 ? 'all' : section]} />
  {#if library.games.length === 0}
    <div class="empty"><Button variant="primary" icon={Plus} onclick={() => void setupFlow.open(null, 'add')}>Add game</Button></div>
  {/if}
{:else}
  <div class="empty">
    <p class="muted">No games match this view.</p>
    <Button onclick={clearFilters}>Clear search and filter</Button>
  </div>
{/if}

<style>
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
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

  /* Fade and rise in; backwards fill so the resting transform stays free for the hover lift. */
  .rise {
    animation: rise var(--motion-base) var(--ease-out) backwards;
    animation-delay: calc(var(--step) * var(--motion-fast) * 0.25);
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(0.75rem);
    }
  }

  .empty {
    display: grid;
    justify-items: center;
    gap: 0.75rem;
    padding: 3rem 1rem;
  }
</style>
