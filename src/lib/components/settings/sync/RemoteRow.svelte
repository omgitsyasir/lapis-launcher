<script lang="ts">
  import Check from 'lucide-svelte/icons/check';
  import CircleAlert from 'lucide-svelte/icons/circle-alert';
  import CloudOff from 'lucide-svelte/icons/cloud-off';
  import Lock from 'lucide-svelte/icons/lock';
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import type { IconComponent } from '../../../icon';
  import {
    canLock, datasetSummary, remoteAction, remoteChip, remoteProvider, usageShare,
    type ChipTone,
  } from '../../../sync-logic';
  import { relativeTime } from '../../../cloud-status';
  import type { RemoteDto } from '../../../sync-types';
  import type { EngineError } from '../../../types';
  import IconTile from '../../patterns/IconTile.svelte';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import StatusChip from '../../patterns/StatusChip.svelte';
  import Button from '../../ui/Button.svelte';
  import { PROVIDER_ICONS } from './provider-icons';
  import RowMenu from './RowMenu.svelte';

  type MenuId = 'rename' | 'datasets' | 'test' | 'lock' | 'remove';

  type Props = {
    remote: RemoteDto;
    now: number;
    syncing: boolean;
    waiting: boolean;
    busy: boolean;
    error: EngineError | null;
    onaction: (kind: 'authorize' | 'unlock' | 'create' | 'editConfig') => void;
    oncancelsignin: () => void;
    onmenu: (id: MenuId) => void;
  };

  let { remote, now, syncing, waiting, busy, error, onaction, oncancelsignin, onmenu }: Props = $props();

  const CHIP_ICONS: Record<ChipTone, IconComponent> = {
    installed: Check, neutral: CloudOff, syncing: RefreshCw, warn: CircleAlert, error: CircleAlert,
  };

  const look = $derived(PROVIDER_ICONS[remoteProvider(remote.config)]);
  const chip = $derived(remoteChip(remote.status.state, syncing));
  const action = $derived(remoteAction(remote));
  const share = $derived(usageShare(remote.status));
  const what = $derived(datasetSummary(remote.datasets));
  const detail = $derived(
    `Syncs ${what === 'Everything' ? 'everything' : what}` +
      (remote.lastSyncAt ? ` · last synced ${relativeTime(remote.lastSyncAt, now)}` : ' · never synced'),
  );
  const entries = $derived([
    { id: 'rename', label: 'Rename' },
    { id: 'datasets', label: 'Choose what syncs' },
    { id: 'test', label: 'Test connection' },
    ...(canLock(remote) ? [{ id: 'lock', label: 'Lock' }] : []),
    { id: 'remove', label: 'Remove', danger: true },
  ]);
  const note = $derived(
    ['degraded', 'error', 'offline'].includes(remote.status.state) ? (remote.status.message ?? null) : null,
  );
</script>

<div class="remote">
  <div class="top">
    <div class="tile">
      <IconTile
        icon={look.icon}
        tone={look.tone}
        value={remote.name}
        label={detail}
        progress={share ?? undefined}
        fillKey={share === null ? undefined : `usage-${remote.remoteId}`}
        bare
      />
    </div>
    <div class="side">
      <StatusChip tone={chip.tone} icon={CHIP_ICONS[chip.tone]} label={chip.label} />
      {#if waiting}
        <Button size="sm" variant="ghost" onclick={oncancelsignin}>Cancel</Button>
      {:else if action}
        <Button
          size="sm"
          variant="primary"
          icon={action.kind === 'unlock' ? Lock : undefined}
          disabled={busy}
          onclick={() => onaction(action.kind)}
        >
          {action.label}
        </Button>
      {/if}
      <RowMenu label={`Actions for ${remote.name}`} {entries} onpick={(id) => onmenu(id as MenuId)} />
    </div>
  </div>
  {#if waiting}
    <p class="hint" role="status">Waiting for sign-in in your browser…</p>
  {:else if note}
    <p class="hint">{note}</p>
  {/if}
  {#if error}<ProblemRow message={error.message} code={error.code} />{/if}
</div>

<style>
  .remote {
    display: grid;
    gap: var(--space-2);
    padding: 0.75rem var(--space-4);
  }

  .remote:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }

  .top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: 0.6875rem var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-elevated);
  }

  .tile {
    flex: 1 1 14rem;
    min-width: 0;
  }

  .side {
    display: flex;
    flex: 0 1 auto;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
    min-width: 0;
    margin-left: auto;
  }

  p {
    margin: 0;
  }
</style>
