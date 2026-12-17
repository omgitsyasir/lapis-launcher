<script lang="ts">
  import Apple from 'lucide-svelte/icons/apple';
  import Monitor from 'lucide-svelte/icons/monitor';
  import Smartphone from 'lucide-svelte/icons/smartphone';
  import Terminal from 'lucide-svelte/icons/terminal';
  import type { IconComponent } from '../../../icon';
  import { deviceLabel } from '../../../device-label';
  import { memberText } from '../../../sync-group';
  import { lastSyncedText, osLabel, viaText, type DeviceRowData } from '../../../sync-logic';
  import type { RemoteDto } from '../../../sync-types';
  import type { EngineError } from '../../../types';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import Button from '../../ui/Button.svelte';
  import RowMenu from './RowMenu.svelte';

  type Props = {
    device: DeviceRowData;
    remotes: RemoteDto[];
    now: number;
    busy: boolean;
    error: EngineError | null;
    onunlink: () => void;
    onremove: () => void;
    onfinish: () => void;
    /** Only looking: no menu and no Remove; Finish linking stays. */
    readonly?: boolean;
  };

  let { device, remotes, now, busy, error, onunlink, onremove, onfinish, readonly = false }: Props = $props();
  const label = $derived(deviceLabel(device.name, device.p2pDeviceId ?? device.engineDeviceId ?? device.key));

  const ICONS: Record<string, IconComponent> = { windows: Monitor, macos: Apple, linux: Terminal };

  const Icon = $derived(ICONS[device.os ?? ''] ?? Smartphone);
  const subtitle = $derived(
    [
      device.os ? osLabel(device.os) : null,
      memberText(device.member, now),
      lastSyncedText(device.lastSyncAt, now),
      viaText(device.via, remotes),
    ]
      .filter((part) => part !== null)
      .join(' · '),
  );
  const entries = $derived([
    ...(device.p2pDeviceId && !device.linking
      ? [{ id: 'unlink', label: 'Stop syncing, stay friends' }]
      : []),
    { id: 'remove', label: 'Remove device', danger: true },
  ]);
</script>

<div class="device">
  <span class="tile" aria-hidden="true"><Icon size="1.125rem" strokeWidth={1.5} /></span>
  <div class="text">
    <h4>
      {label}
      {#if device.online}<span class="dot" role="img" aria-label="Online" title="Online"></span>{/if}
    </h4>
    <p class="muted">{subtitle}</p>
  </div>
  {#if !device.linking && !readonly}
    <RowMenu
      label={`Actions for ${label}`}
      {entries}
      onpick={(id) => (id === 'unlink' ? onunlink() : onremove())}
    />
  {/if}
  {#if device.linking}
    <div class="note">
      <ProblemRow message="Linking did not finish." fixLabel="Finish linking" onfix={onfinish} />
      {#if !readonly}
        <Button size="sm" variant="ghost" disabled={busy} onclick={onremove}>Remove</Button>
      {/if}
    </div>
  {/if}
  {#if error}
    <div class="note"><ProblemRow message={error.message} code={error.code} /></div>
  {/if}
</div>

<style>
  .device {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: 0.875rem var(--space-4);
  }

  .device:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }

  .tile {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 2.25rem;
    height: 2.25rem;
    border-radius: calc(var(--radius-base) * 1.1);
    background: var(--bg-elevated);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .text {
    flex: 1 1 10rem;
    min-width: 0;
  }

  h4 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-weight: 600;
  }

  p {
    font-size: 0.8125rem;
  }

  .dot {
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    background: var(--status-installed);
  }

  .note {
    display: flex;
    flex: 1 1 100%;
    align-items: center;
    gap: var(--space-2);
  }

  .note :global(.problem) {
    flex: 1;
  }
</style>
