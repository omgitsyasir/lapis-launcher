<script lang="ts">
  import Award from 'lucide-svelte/icons/award';
  import Check from 'lucide-svelte/icons/check';
  import Cloud from 'lucide-svelte/icons/cloud-check';
  import CloudOff from 'lucide-svelte/icons/cloud-off';
  import Package from 'lucide-svelte/icons/package';
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import Star from 'lucide-svelte/icons/star';
  import TriangleAlert from 'lucide-svelte/icons/triangle-alert';
  import Zap from 'lucide-svelte/icons/zap';
  import { cloudLabel } from '../../cloud-status';
  import { formatBytes, reviewLabel } from '../../format';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import { statusOf } from '../../status';
  import { saves } from '../../stores/saves.svelte';
  import StatusChip from '../patterns/StatusChip.svelte';

  type Props = { game: GameView; details: GameDetails | null; onresolve: () => void };

  let { game, details, onresolve }: Props = $props();

  let status = $derived(statusOf(game));
  let notInstalled = $derived(game.state === 'Catalog' || game.state === 'Available');
  let cloud = $derived(saves.cloudOf(game.id));
  let review = $derived(details?.review ?? null);
  let reviewText = $derived(review ? reviewLabel(review.score) : null);

  const CLOUD_ICON = { synced: Cloud, syncing: RefreshCw, conflict: TriangleAlert, off: CloudOff };
  const CLOUD_TONE = {
    synced: 'installed',
    syncing: 'syncing',
    conflict: 'warn',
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
  let reviewTone = $derived(
    !review ? ('neutral' as const) : review.score >= 6 ? ('installed' as const) : review.score === 5 ? ('warn' as const) : ('error' as const),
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
    label={cloudLabel(cloud, Date.now())}
    onclick={cloud.kind === 'conflict' ? onresolve : undefined}
  />
  {#if game.overlays.length}
    <StatusChip tone="emulator" icon={Zap} label="Steam emulator" />
  {/if}
  {#if review && reviewText}
    <StatusChip
      tone={reviewTone}
      icon={Star}
      label={`${reviewText}${review.percent === null ? '' : ` · ${review.percent}%`}`}
    />
  {/if}
  {#if details?.metacritic}
    <StatusChip tone="neutral" icon={Award} label={`Metacritic ${details.metacritic}`} />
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
