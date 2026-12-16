<script lang="ts">
  import Copy from 'lucide-svelte/icons/copy';
  import { onMount } from 'svelte';
  import { copyText, p2pStatusPill } from '../../p2p-status';
  import { p2p } from '../../stores/p2p.svelte';
  import { sync } from '../../stores/sync.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import FriendList from './FriendList.svelte';
  import FriendsDevicesNote from './FriendsDevicesNote.svelte';
  import FriendsTabs from './FriendsTabs.svelte';
  import IncomingOffers from './IncomingOffers.svelte';
  import MyDevicesTab from './MyDevicesTab.svelte';
  import OutgoingOffers from './OutgoingOffers.svelte';
  import PairingCard from './PairingCard.svelte';

  onMount(() => {
    void sync.start();
    void p2p.start().then(() => p2p.refreshStatus().catch(() => undefined));
  });

  let status = $derived(p2p.status);
  let shown = $derived(p2pStatusPill(status));
</script>

<div class="head">
  <h1>Friends</h1>
</div>
<FriendsTabs value={ui.friendsTab} onchange={(next) => (ui.friendsTab = next)} />
<div id="friends-panel" role="tabpanel" aria-labelledby="friends-tab-{ui.friendsTab}">
  {#if ui.friendsTab === 'devices'}
    <MyDevicesTab />
  {:else if !p2p.running}
    <Card>
      <h2>Peer-to-peer is not running</h2>
      <p><Pill tone={shown.tone}>{shown.label}</Pill></p>
      {#if status?.detail}
        <p>{status.detail}</p>
      {/if}
      <p class="muted">Turn it on, and see what it needs, in Settings.</p>
      <Button variant="primary" onclick={() => p2p.openSettings()}>Open Settings › P2P</Button>
    </Card>
  {:else}
    <div class="stack">
      <Card>
        <h2>This device</h2>
        <p>{status?.deviceName ?? 'This PC'}</p>
        {#if status?.deviceId}
          <p class="id">
            <span class="mono muted">{status.deviceId}</span>
            <Button
              size="sm"
              variant="ghost"
              icon={Copy}
              aria-label="Copy device id"
              onclick={() => copyText(status?.deviceId ?? '')}
            />
          </p>
        {/if}
      </Card>
      <FriendsDevicesNote />
      <PairingCard />
      <FriendList />
      <IncomingOffers />
      <OutgoingOffers />
    </div>
  {/if}
</div>

<style>
  .head {
    margin-bottom: var(--space-3);
  }

  .stack {
    display: grid;
    gap: 0.75rem;
  }

  p {
    margin: 0.375rem 0;
    overflow-wrap: anywhere;
  }

  .id {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
</style>
