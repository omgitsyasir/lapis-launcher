<script lang="ts">
  import Calendar from 'lucide-svelte/icons/calendar';
  import Clock from 'lucide-svelte/icons/clock';
  import HardDrive from 'lucide-svelte/icons/hard-drive';
  import { formatBytes, formatDate, formatPlaytime } from '../../format';
  import type { GameView } from '../../game';

  let { game }: { game: GameView } = $props();

  let stats = $derived([
    { icon: Clock, label: 'Played', value: formatPlaytime(game.playtimeMinutes) },
    { icon: Calendar, label: 'Last played', value: game.lastPlayed ? formatDate(game.lastPlayed) : 'Never' },
    { icon: HardDrive, label: 'On disk', value: game.sizeBytes === null ? 'Unknown' : formatBytes(game.sizeBytes) },
  ]);
</script>

<dl>
  {#each stats as { icon: Icon, label, value } (label)}
    <div class="stat">
      <Icon size="1.125rem" strokeWidth={1.5} aria-hidden="true" />
      <div class="text">
        <dt class="muted">{label}</dt>
        <dd class="mono">{value}</dd>
      </div>
    </div>
  {/each}
</dl>

<style>
  dl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-5);
    margin-left: auto;
  }

  .stat {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-muted);
  }

  .text {
    display: flex;
    flex-direction: column-reverse;
  }

  dd {
    color: var(--text-primary);
    font-size: var(--text-sm);
    font-weight: 650;
  }

  dt {
    font-size: var(--text-xs);
  }
</style>
