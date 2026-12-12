<script lang="ts">
  import { formatPlaytime } from '../../format';
  import type { GameView } from '../../game';
  import { GAME_STATUS } from '../../status';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import Cover from './Cover.svelte';

  type Props = { game: GameView; onopen: () => void; onkeydown: (event: KeyboardEvent) => void };

  let { game, onopen, onkeydown }: Props = $props();
  let status = $derived(GAME_STATUS[game.state]);
</script>

<button type="button" class="tile" data-tile onclick={onopen} {onkeydown}>
  <Card as="span" padded={false}>
    <Cover title={game.title} cover={game.cover} header={game.header} />
    <span class="info">
      <span class="title">{game.title}</span>
      <span class="meta">
        <Pill tone={status.tone}>{status.label}</Pill>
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
