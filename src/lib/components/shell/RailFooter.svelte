<script lang="ts">
  import Settings from 'lucide-svelte/icons/settings';
  import { railStatus } from '../../rail-status';
  import { library } from '../../stores/library.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import { ui } from '../../stores/ui.svelte';
  import SidebarItem from '../ui/SidebarItem.svelte';

  // Live sync is not set up yet (P6), so it reads "off"; preview data shows the synced variant.
  const status = $derived(
    railStatus({
      deviceName: p2p.status?.deviceName ?? (library.isPreviewData ? 'Desktop' : null),
      pairedCount: library.isPreviewData ? Math.max(p2p.friends.length, 2) : p2p.friends.length,
      sync: library.isPreviewData ? 'synced' : 'off',
    }),
  );
</script>

<footer>
  <SidebarItem icon={Settings} label="Settings" onclick={() => (ui.settingsOpen = true)} />
  <p class="status" title={status.text}>
    <span class="dot {status.tone}" aria-hidden="true"></span>
    <span class="text">{status.text}</span>
  </p>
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
    margin: 0.5rem 0 0;
    padding: 0.625rem 0.375rem 0;
    border-top: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: 0.75rem;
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
