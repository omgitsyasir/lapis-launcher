<script lang="ts">
  import Cloud from 'lucide-svelte/icons/cloud-check';
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import Star from 'lucide-svelte/icons/star';
  import TriangleAlert from 'lucide-svelte/icons/triangle-alert';
  import { cloudLabel } from '../../cloud-status';
  import { formatPlaytime } from '../../format';
  import type { GameView } from '../../game';
  import { statusOf } from '../../status';
  import { saves } from '../../stores/saves.svelte';
  import StatusChip from '../patterns/StatusChip.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import Cover from './Cover.svelte';

  type Props = { game: GameView; onopen: () => void; onkeydown: (event: KeyboardEvent) => void };

  let { game, onopen, onkeydown }: Props = $props();
  let status = $derived(statusOf(game));
  // Compact cloud chip: hidden when off, so the grid stays clean.
  let cloud = $derived(saves.cloudOf(game.id));
  const CLOUD = {
    synced: { icon: Cloud, tone: 'installed' },
    syncing: { icon: RefreshCw, tone: 'syncing' },
    conflict: { icon: TriangleAlert, tone: 'warn' },
  } as const;
</script>

<button type="button" class="tile" data-tile onclick={onopen} {onkeydown}>
  <Card as="span" padded={false}>
    <span class="art">
      <Cover title={game.title} cover={game.cover} header={game.header} />
      {#if game.favorite}
        <span class="star" role="img" aria-label="Favorite">
          <Star size="1rem" strokeWidth={1.5} fill="currentColor" aria-hidden="true" />
        </span>
      {/if}
      {#if cloud.kind !== 'off'}
        <span class="cloud">
          <StatusChip
            compact
            tone={CLOUD[cloud.kind].tone}
            icon={CLOUD[cloud.kind].icon}
            label={cloudLabel(cloud, Date.now())}
          />
        </span>
      {/if}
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

<style>
  .tile {
    display: block;
    width: 100%;
    border-radius: var(--radius-base);
    text-align: left;
  }

  .tile:hover :global(.card) {
    border-color: var(--border-strong);
    background: var(--bg-hover);
  }

  .art {
    position: relative;
    display: block;
  }

  .star {
    position: absolute;
    top: 0.375rem;
    right: 0.375rem;
    display: inline-flex;
    padding: 0.25rem;
    border-radius: 999px;
    background: var(--bg-elevated);
    color: var(--accent);
  }

  .cloud {
    position: absolute;
    bottom: 0.375rem;
    left: 0.375rem;
    display: inline-flex;
    border-radius: 999px;
    background: var(--bg-elevated);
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
