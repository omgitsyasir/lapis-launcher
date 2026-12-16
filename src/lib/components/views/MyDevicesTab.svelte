<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { onMount } from 'svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import { sync } from '../../stores/sync.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import AddDeviceDialog from '../settings/sync/AddDeviceDialog.svelte';
  import DeviceRow from '../settings/sync/DeviceRow.svelte';
  import P2pOffNotice from '../settings/sync/P2pOffNotice.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';

  const TICK_MS = 30_000;

  let now = $state(Date.now());
  let adding = $state<AddDeviceDialog>();

  onMount(() => {
    const timer = setInterval(() => (now = Date.now()), TICK_MS);
    return () => clearInterval(timer);
  });
</script>

<Card>
  <h2>My devices</h2>
  <p class="muted">Your own computers and handhelds. They get your saves, achievements and playtime.</p>
  {#if !p2p.running}
    <P2pOffNotice />
  {:else}
    <div class="buttons">
      <Button icon={Plus} onclick={() => adding?.open()}>Add my device</Button>
      <Button variant="ghost" onclick={() => sync.openSettings()}>Manage in Settings</Button>
    </div>
    <div class="list">
      {#each sync.rows as device (device.key)}
        <DeviceRow
          {device}
          remotes={sync.remotes}
          {now}
          busy={sync.isPending(`link:${device.key}`)}
          error={sync.errors[`link:${device.key}`] ?? null}
          readonly
          onunlink={() => undefined}
          onremove={() => undefined}
          onfinish={() => void sync.finishLinking(device)}
        />
      {:else}
        <EmptyState text="Link your other devices" hint="Add one to keep your saves in step." />
      {/each}
    </div>
  {/if}
</Card>
<AddDeviceDialog bind:this={adding} />

<style>
  p {
    margin: var(--space-1) 0;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }

  .list {
    margin-top: var(--space-2);
  }
</style>
