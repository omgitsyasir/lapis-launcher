<script lang="ts">
  import Download from 'lucide-svelte/icons/download';
  import Play from 'lucide-svelte/icons/play';
  import Square from 'lucide-svelte/icons/square';
  import { formatBytes, formatDate, formatPlaytime } from '../../format';
  import { GAME_STATUS } from '../../status';
  import { library } from '../../stores/library.svelte';
  import type { GameState } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';

  let { id }: { id: string } = $props();

  const ACTIONS: Record<GameState, { label: string; icon: typeof Play }> = {
    installed: { label: 'Play', icon: Play },
    running: { label: 'Stop', icon: Square },
    not_installed: { label: 'Install', icon: Download },
    failed: { label: 'Retry install', icon: Download },
    queued: { label: 'Queued', icon: Download },
  };

  let game = $derived(library.find(id));

  // Keyboard users land on the title instead of losing focus with the grid.
  const focusOnMount = (node: HTMLElement) => node.focus({ preventScroll: true });
</script>

{#if game}
  {@const status = GAME_STATUS[game.state]}
  {@const action = ACTIONS[game.state]}
  <article>
    <header class="hero">
      <img class="tint" src={game.cover} alt="" />
      <img class="cover" src={game.cover} alt="" width="300" height="400" />
      <div class="heading">
        <h1 tabindex="-1" {@attach focusOnMount}>{game.title}</h1>
        <p class="muted">{game.developer} · {game.genre}</p>
        <Pill tone={status.tone}>{status.label}</Pill>
        <p class="mono">{formatPlaytime(game.playtimeMinutes)} played</p>
        <Button
          variant="primary"
          icon={action.icon}
          disabled={game.state === 'queued'}
          onclick={() => library.toggle(id)}
        >
          {action.label}
        </Button>
      </div>
    </header>
    <Card>
      <h2>About</h2>
      <p>{game.description}</p>
      <dl>
        <dt class="muted">Version</dt>
        <dd class="mono">{game.version}</dd>
        <dt class="muted">Size</dt>
        <dd class="mono">{formatBytes(game.sizeBytes)}</dd>
        <dt class="muted">Last played</dt>
        <dd class="mono">{game.lastPlayed ? formatDate(game.lastPlayed) : 'Never'}</dd>
      </dl>
    </Card>
  </article>
{:else}
  <p class="muted">That game is no longer in the library.</p>
{/if}

<style>
  .hero {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 1.25rem;
    margin: -1.25rem -1.25rem 1.25rem;
    padding: 2.5rem 1.25rem 1.25rem;
    overflow: hidden;
    isolation: isolate;
  }

  .tint {
    position: absolute;
    inset: 0;
    z-index: -2;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: blur(48px) saturate(1.2);
    transform: scale(1.3);
    opacity: 0.6;
  }

  .hero::after {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: linear-gradient(to bottom, var(--scrim), var(--bg-canvas));
  }

  .cover {
    width: 10rem;
    height: auto;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  .heading {
    display: grid;
    flex: 1 1 12rem;
    justify-items: start;
    gap: 0.5rem;
  }

  h2 {
    margin-bottom: 0.5rem;
  }

  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.25rem 1rem;
    margin-top: 1rem;
  }
</style>
