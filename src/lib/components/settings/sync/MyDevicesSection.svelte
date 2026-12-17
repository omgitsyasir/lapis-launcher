<script lang="ts">
  import Check from 'lucide-svelte/icons/check';
  import CircleAlert from 'lucide-svelte/icons/circle-alert';
  import CloudOff from 'lucide-svelte/icons/cloud-off';
  import Plus from 'lucide-svelte/icons/plus';
  import { deviceLabel } from '../../../device-label';
  import { p2p } from '../../../stores/p2p.svelte';
  import { sync } from '../../../stores/sync.svelte';
  import type { IconComponent } from '../../../icon';
  import { groupHeader } from '../../../sync-group';
  import type { ChipTone, DeviceRowData } from '../../../sync-logic';
  import EmptyState from '../../patterns/EmptyState.svelte';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import StatusChip from '../../patterns/StatusChip.svelte';
  import Button from '../../ui/Button.svelte';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import DeviceRow from './DeviceRow.svelte';
  import P2pOffNotice from './P2pOffNotice.svelte';

  type Props = { now: number; onadd: () => void };

  let { now, onadd }: Props = $props();

  const CHIP_ICONS: Record<ChipTone, IconComponent> = {
    installed: Check, neutral: CloudOff, syncing: Check, warn: CircleAlert, error: CircleAlert,
  };

  const header = $derived(groupHeader(sync.groupRemote));

  function headerAction(kind: 'repair' | 'p2pSettings'): void {
    if (kind === 'repair') void sync.repairGroup();
    else p2p.openSettings();
  }

  let removing = $state<DeviceRowData | null>(null);
  let confirm = $state<ConfirmDialog>();

  function askRemove(device: DeviceRowData): void {
    removing = device;
    confirm?.open(
      `${deviceLabel(device.name, device.p2pDeviceId ?? device.engineDeviceId ?? device.key)} will stop receiving your saves, achievements and playtime. Its past changes stay.`,
    );
  }

  const remove = async () => (removing ? sync.removeDevice(removing) : null);
</script>

<SettingsSection title="My devices" description="Your own computers and handhelds. They get your saves, achievements and playtime. Friends are on the Friends page.">
  {#if header}
    <div class="status">
      <StatusChip tone={header.tone} icon={CHIP_ICONS[header.tone]} label={header.label} />
      {#if header.action}
        {@const action = header.action}
        <Button
          size="sm"
          variant={action.kind === 'repair' ? 'primary' : 'secondary'}
          disabled={sync.isPending('repair')}
          onclick={() => headerAction(action.kind)}
        >
          {action.label}
        </Button>
      {/if}
    </div>
    {#if sync.errors.group}
      <div class="status"><ProblemRow message={sync.errors.group.message} code={sync.errors.group.code} /></div>
    {/if}
  {/if}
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
      <P2pOffNotice />
    {/if}
  </div>
</SettingsSection>

<ConfirmDialog bind:this={confirm} title="Remove device" confirmLabel="Remove device" onconfirm={remove} />

<style>
  .empty,
  .status,
  .add {
    padding: 0.875rem var(--space-4);
  }

  .status {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  .add {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    border-top: 1px solid var(--border-subtle);
  }

</style>
