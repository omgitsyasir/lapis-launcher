<script lang="ts">
  import { onMount } from 'svelte';
  import { p2p } from '../../../stores/p2p.svelte';
  import { sync } from '../../../stores/sync.svelte';
  import Notice from '../../patterns/Notice.svelte';
  import Button from '../../ui/Button.svelte';

  onMount(() => void p2p.start());

  /** Turns the service on here; without the extension, Settings says what is missing. */
  async function turnOn(): Promise<void> {
    if (!p2p.status?.installed) return p2p.openSettings();
    await p2p.setEnabled(true);
    void sync.readDevices();
  }
</script>

<div class="off">
  <Notice tone="info" role="note">Turn on peer-to-peer to link your devices.</Notice>
  <Button size="sm" variant="primary" disabled={p2p.isPending('enable')} onclick={() => void turnOn()}>
    Turn on
  </Button>
</div>

<style>
  .off {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }
</style>
