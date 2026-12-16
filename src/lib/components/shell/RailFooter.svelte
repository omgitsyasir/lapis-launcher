<script lang="ts">
  import Settings from 'lucide-svelte/icons/settings';
  import { railStatus, railSyncState } from '../../rail-status';
  import { conflicts } from '../../stores/conflicts.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import { sync } from '../../stores/sync.svelte';
  import { ui } from '../../stores/ui.svelte';
  import SidebarItem from '../ui/SidebarItem.svelte';

  // From the sync store: no remote is off, a running pass is syncing, a conflict or a remote
  // that needs the player is a problem, else the count of other devices it keeps in step.
  const status = $derived(
    railStatus({
      deviceName: sync.thisDevice?.name ?? p2p.status?.deviceName,
      pairedCount: sync.otherDevices,
      sync: railSyncState({ remotes: sync.remotes, syncing: sync.busy, conflicts: conflicts.count }),
    }),
  );
</script>

<footer>
  <SidebarItem icon={Settings} label="Settings" onclick={() => (ui.settingsOpen = true)} />
  <button type="button" class="status" title="{status.text}: open Devices and sync" onclick={() => sync.openSettings()}>
    <span class="dot {status.tone}" aria-hidden="true"></span>
    <span class="text">{status.text}</span>
  </button>
</footer>

<style>
  footer {
    margin-top: auto;
    padding-top: 0.5rem;
  }

  .status {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    width: 100%;
    margin: 0.5rem 0 0;
    padding: 0.625rem 0.375rem 0.25rem;
    border: 0;
    border-top: 1px solid var(--border-subtle);
    border-radius: 0;
    background: transparent;
    color: var(--text-secondary);
    font-size: 0.75rem;
    text-align: left;
  }

  .status:hover {
    color: var(--text-primary);
  }

  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dot {
    flex-shrink: 0;
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    background: var(--text-muted);
  }

  .dot.ok {
    background: var(--tone-green);
  }

  .dot.info {
    background: var(--tone-blue);
  }

  .dot.warn {
    background: var(--tone-amber);
  }
</style>
