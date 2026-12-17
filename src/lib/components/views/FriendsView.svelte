<script lang="ts">
  import { onMount } from 'svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import { friends } from '../../stores/friends.svelte';
  import { sync } from '../../stores/sync.svelte';
  import { ui } from '../../stores/ui.svelte';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import FriendsPanel from '../friends/FriendsPanel.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import FriendsP2pSection from './FriendsP2pSection.svelte';
  import FriendsTabs from './FriendsTabs.svelte';
  import MyDevicesTab from './MyDevicesTab.svelte';

  onMount(() => {
    void sync.start();
    void friends.start();
    void p2p.start().then(() => p2p.refreshStatus().catch(() => undefined));
  });

  // Without an identity (or a build that has none) the page is the peer-to-peer page as before.
  const identityState = $derived(userIdentity.unavailable ? null : (userIdentity.state?.state ?? null));
</script>

<div class="head">
  <h1>Friends</h1>
</div>
<FriendsTabs value={ui.friendsTab} onchange={(next) => (ui.friendsTab = next)} />
<div id="friends-panel" role="tabpanel" aria-labelledby="friends-tab-{ui.friendsTab}">
  {#if ui.friendsTab === 'devices'}
    <MyDevicesTab />
  {:else if identityState === 'ready'}
    <FriendsPanel />
    <FriendsP2pSection compact />
  {:else if identityState === 'none'}
    <div class="setup">
      <Notice tone="info">Finish setup to add friends.</Notice>
      <Button variant="primary" onclick={() => userIdentity.open()}>Set up</Button>
    </div>
    <FriendsP2pSection />
  {:else}
    <FriendsP2pSection />
  {/if}
</div>

<style>
  .head {
    margin-bottom: var(--space-3);
  }

  .setup {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }
</style>
