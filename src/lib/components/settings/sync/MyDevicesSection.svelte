<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { p2p } from '../../../stores/p2p.svelte';
  import { sync } from '../../../stores/sync.svelte';
  import type { DeviceRowData } from '../../../sync-logic';
  import EmptyState from '../../patterns/EmptyState.svelte';
  import Notice from '../../patterns/Notice.svelte';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import Button from '../../ui/Button.svelte';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import DeviceRow from './DeviceRow.svelte';

  type Props = { now: number; onadd: () => void };

  let { now, onadd }: Props = $props();

  let removing = $state<DeviceRowData | null>(null);
  let confirm = $state<ConfirmDialog>();

  function askRemove(device: DeviceRowData): void {
    removing = device;
    confirm?.open(
      `${device.name} will stop receiving your saves, achievements and playtime. Its past changes stay.`,
    );
  }

  const remove = async () => (removing ? sync.removeDevice(removing) : null);
</script>

<SettingsSection title="My devices" description="Your own computers and handhelds. Friends are in the Friends view.">
  {#each sync.rows as device (device.key)}
    <DeviceRow
      {device}
      remotes={sync.remotes}
      {now}
      busy={sync.isPending(`link:${device.key}`)}
      error={sync.errors[`link:${device.key}`] ?? null}
      onunlink={() => void sync.unlink(device)}
      onremove={() => askRemove(device)}
      onfinish={() => void sync.finishLinking(device)}
    />
  {:else}
    <div class="empty"><EmptyState text="No other devices yet." hint="Add one to keep your saves in step." /></div>
  {/each}
  <div class="add">
    <Button icon={Plus} onclick={onadd}>Add my device</Button>
    {#if !p2p.running}
      <Notice tone="info" role="note">Linking devices needs peer-to-peer.</Notice>
      <Button size="sm" onclick={() => p2p.openSettings()}>Open P2P settings</Button>
    {/if}
  </div>
</SettingsSection>

<ConfirmDialog bind:this={confirm} title="Remove device" confirmLabel="Remove device" onconfirm={remove} />

<style>
  .empty,
  .add {
    padding: 0.875rem var(--space-4);
  }

  .add {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    border-top: 1px solid var(--border-subtle);
  }

</style>
