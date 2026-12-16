<script lang="ts">
  import Check from 'lucide-svelte/icons/check';
  import Clock from 'lucide-svelte/icons/clock';
  import Cloud from 'lucide-svelte/icons/cloud';
  import CloudCheck from 'lucide-svelte/icons/cloud-check';
  import CloudOff from 'lucide-svelte/icons/cloud-off';
  import Package from 'lucide-svelte/icons/package';
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import TriangleAlert from 'lucide-svelte/icons/triangle-alert';
  import Zap from 'lucide-svelte/icons/zap';
  import { cloudLabel } from '../../cloud-status';
  import { formatBytes } from '../../format';
  import type { GameView } from '../../game';
  import { statusOf } from '../../status';
  import { clock } from '../../stores/clock.svelte';
  import { saves } from '../../stores/saves.svelte';
  import StatusChip from '../patterns/StatusChip.svelte';

  type Props = { game: GameView; onresolve: () => void };

  let { game, onresolve }: Props = $props();

  let status = $derived(statusOf(game));
  let notInstalled = $derived(game.state === 'Catalog' || game.state === 'Available');
  let cloud = $derived(saves.cloudOf(game.id));

  const CLOUD_ICON = {
    synced: CloudCheck,
    syncing: RefreshCw,
    pending: Clock,
    conflict: TriangleAlert,
    notSynced: Cloud,
    off: CloudOff,
  };
  const CLOUD_TONE = {
    synced: 'installed',
    syncing: 'syncing',
    pending: 'neutral',
    conflict: 'warn',
    notSynced: 'neutral',
    off: 'neutral',
  } as const;
  // Only the plain states are green; anything that needs a look is amber or red.
  const STATE_TONE = { installed: 'installed', running: 'installed', warn: 'warn', error: 'error' } as const;

  let installedTone = $derived(
    STATE_TONE[status.tone as keyof typeof STATE_TONE] ?? ('neutral' as const),
  );
  let notInstalledLabel = $derived(
    game.sizeBytes === null ? 'Not installed' : `Not installed · ${formatBytes(game.sizeBytes)}`,
  );
</script>

<div class="chips">
  {#if notInstalled}
    <StatusChip tone="neutral" icon={Package} label={notInstalledLabel} />
  {:else}
    <StatusChip tone={installedTone} icon={Check} label={status.label} />
  {/if}
  <StatusChip
    tone={CLOUD_TONE[cloud.kind]}
    icon={CLOUD_ICON[cloud.kind]}
    label={cloudLabel(cloud, clock.now)}
    onclick={cloud.kind === 'conflict' ? onresolve : undefined}
  />
  {#if game.overlays.length}
    <StatusChip tone="emulator" icon={Zap} label="Steam emulator" />
  {/if}
</div>

<style>
  .chips {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
