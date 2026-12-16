<script lang="ts">
  import Clock from 'lucide-svelte/icons/clock';
  import Cloud from 'lucide-svelte/icons/cloud-check';
  import Play from 'lucide-svelte/icons/play';
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import Star from 'lucide-svelte/icons/star';
  import TriangleAlert from 'lucide-svelte/icons/triangle-alert';
  import { cloudLabel } from '../../cloud-status';
  import { formatPlaytime } from '../../format';
  import type { GameView } from '../../game';
  import { statusOf } from '../../status';
  import { primaryAction } from '../../setup-logic';
  import { clock } from '../../stores/clock.svelte';
  import { conflicts } from '../../stores/conflicts.svelte';
  import { library } from '../../stores/library.svelte';
  import { saves } from '../../stores/saves.svelte';
  import StatusChip from '../patterns/StatusChip.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import Cover from './Cover.svelte';

  type Props = { game: GameView; onopen: () => void; onkeydown: (event: KeyboardEvent) => void };

  let { game, onopen, onkeydown }: Props = $props();
  let status = $derived(statusOf(game));
  // Same rule as the game page: Play only for a game that is set up and not running.
  let playable = $derived(
    primaryAction({
      setup: game.setup,
      canPlay: game.canPlay,
      running: game.state === 'Running' || game.state === 'Suspended',
      resumable: false,
    }) === 'play' && !library.pending.has(game.id),
  );
  // Compact cloud chip: hidden when off or not synced, so the grid stays clean. A conflict is a
  // button, so it sits beside the tile's own button, not inside it.
  let cloud = $derived(saves.cloudOf(game.id));
  const CLOUD = {
    synced: { icon: Cloud, tone: 'installed' },
    syncing: { icon: RefreshCw, tone: 'syncing' },
    pending: { icon: Clock, tone: 'neutral' },
  } as const;
</script>

<div class="tile">
  <div class="lift">
    <button type="button" class="open" data-tile onclick={onopen} {onkeydown}>
      <Card as="span" padded={false}>
        <span class="art">
          <Cover title={game.title} cover={game.cover} header={game.header} skeleton />
          <span class="badges">
            {#if game.favorite}
              <span class="star" role="img" aria-label="Favorite">
                <Star size="1rem" strokeWidth={1.5} fill="currentColor" aria-hidden="true" />
              </span>
            {/if}
            {#if cloud.kind === 'synced' || cloud.kind === 'syncing' || cloud.kind === 'pending'}
              <span class="cloud">
                <StatusChip
                  compact
                  tone={CLOUD[cloud.kind].tone}
                  icon={CLOUD[cloud.kind].icon}
                  label={cloudLabel(cloud, clock.now)}
                />
              </span>
            {/if}
          </span>
        </span>
        <span class="info">
          <span class="title">{game.title}</span>
          <span class="meta">
            <Pill tone={status.tone}>{status.label}</Pill>
            {#if game.hidden}<Pill>Hidden</Pill>{/if}
            <span class="mono muted">{formatPlaytime(game.playtimeMinutes)}</span>
          </span>
        </span>
      </Card>
    </button>
    {#if cloud.kind === 'conflict'}
      <span class="cloud conflict">
        <StatusChip
          compact
          tone="warn"
          icon={TriangleAlert}
          label={`${cloudLabel(cloud, clock.now)}: ${game.title}`}
          onclick={() => conflicts.open(game.id)}
        />
      </span>
    {/if}
    {#if playable}
      <span class="overlay">
        <Button
          variant="primary"
          icon={Play}
          class="play"
          aria-label={`Play ${game.title}`}
          onclick={() => void library.launch(game.id)}
        >
          Play
        </Button>
      </span>
    {/if}
  </div>
</div>

<style>
  /* The tile is the hover target and never moves; the lift happens on the inner element. */
  .tile {
    border-radius: var(--radius-base);
  }

  .lift {
    position: relative;
    isolation: isolate;
    border-radius: var(--radius-base);
  }

  .open {
    display: block;
    width: 100%;
    border-radius: var(--radius-base);
    text-align: left;
  }

  .open:hover :global(.card) {
    border-color: var(--border-strong);
    background: var(--bg-hover);
  }

  /* Soft accent glow: a pseudo-element faded in by opacity, never an animated shadow. */
  .lift::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: var(--radius-base);
    box-shadow: 0 0.5rem 1.5rem color-mix(in oklab, var(--accent) 35%, transparent);
    opacity: 0;
    transition: opacity var(--motion-base) var(--ease-standard);
  }

  .tile:hover .lift::before,
  .tile:has(:focus-visible) .lift::before {
    opacity: 1;
  }

  @media (prefers-reduced-motion: no-preference) {
    .lift {
      transition: transform var(--motion-base) var(--ease-out);
    }

    .tile:hover .lift,
    .tile:has(:focus-visible) .lift {
      transform: translateY(-0.2rem);
    }
  }

  /* Covers the art area (2:3) so Play sits centred on the cover. */
  .overlay {
    position: absolute;
    inset: 1px 1px auto;
    aspect-ratio: 2 / 3;
    display: grid;
    place-items: center;
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--motion-base) var(--ease-standard);
  }

  .overlay :global(.play) {
    pointer-events: auto;
  }

  .tile:hover .overlay,
  .tile:focus-within .overlay {
    opacity: 1;
  }

  .art {
    position: relative;
    display: block;
  }

  /* Top-right corner, clear of the title band along the cover's bottom edge. */
  .badges {
    position: absolute;
    top: 0.375rem;
    right: 0.375rem;
    display: flex;
    align-items: center;
    gap: 0.25rem;
  }

  .star {
    display: inline-flex;
    padding: 0.25rem;
    border-radius: 999px;
    background: var(--bg-elevated);
    color: var(--accent);
  }

  .cloud {
    display: inline-flex;
    border-radius: 999px;
    background: var(--bg-elevated);
  }

  .conflict {
    position: absolute;
    top: 0.375rem;
    left: 0.375rem;
  }

  .info {
    display: grid;
    gap: 0.375rem;
    padding: 0.5rem 0.625rem 0.625rem;
  }

  .title {
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.25rem;
    font-size: 0.75rem;
  }
</style>
