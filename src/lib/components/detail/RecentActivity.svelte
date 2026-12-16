<script lang="ts">
  import Clock from 'lucide-svelte/icons/clock';
  import CloudCheck from 'lucide-svelte/icons/cloud-check';
  import History from 'lucide-svelte/icons/history';
  import { recentActivity, type ActivityKind } from '../../activity-logic';
  import type { GameView } from '../../game';
  import type { IconComponent } from '../../icon';
  import { p2p } from '../../stores/p2p.svelte';
  import { saves } from '../../stores/saves.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Card from '../ui/Card.svelte';
  import CardLabel from './CardLabel.svelte';

  let { game }: { game: GameView } = $props();

  const LOOK: Record<ActivityKind, { icon: IconComponent; tone: string }> = {
    snapshot: { icon: History, tone: 'blue' },
    sync: { icon: CloudCheck, tone: 'green' },
    played: { icon: Clock, tone: 'violet' },
  };

  // Only this device's name is known; other devices are left unnamed.
  const deviceName = (id: string) => (p2p.status?.deviceId === id ? p2p.status.deviceName : null);

  let items = $derived(
    recentActivity({
      saves: saves.of(game.id),
      cloud: saves.cloudOf(game.id),
      lastPlayed: game.lastPlayed,
      now: Date.now(),
      deviceName,
    }),
  );
</script>

<Card aria-label="Recent activity">
  <CardLabel text="Recent activity" />
  {#if items.length}
    <ul>
      {#each items as item (item.key)}
        {@const look = LOOK[item.kind]}
        <li>
          <span class="square" style:--tone={`var(--tone-${look.tone})`} aria-hidden="true">
            <look.icon size="1rem" strokeWidth={1.75} />
          </span>
          <div class="text">
            <b>{item.text}</b>
            <span class="muted">{item.device ? `${item.when} · ${item.device}` : item.when}</span>
          </div>
        </li>
      {/each}
    </ul>
  {:else}
    <EmptyState text="Nothing yet." />
  {/if}
</Card>

<style>
  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) 0;
    border-top: 1px solid var(--border-subtle);
  }

  li:first-child {
    padding-top: 0;
    border-top: 0;
  }

  .square {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 1.75rem;
    height: 1.75rem;
    border-radius: calc(var(--radius-base) * 0.75);
    background: color-mix(in oklab, var(--tone) 16%, transparent);
    color: var(--tone);
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  b {
    font-size: var(--text-sm);
    font-weight: 600;
  }

  .muted {
    font-size: var(--text-xs);
  }
</style>
