<script lang="ts">
  import Monitor from 'lucide-svelte/icons/monitor';
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import Check from 'lucide-svelte/icons/check';
  import CircleAlert from 'lucide-svelte/icons/circle-alert';
  import CloudOff from 'lucide-svelte/icons/cloud-off';
  import { osLabel, overallChip, validDeviceName } from '../../../sync-logic';
  import { sync } from '../../../stores/sync.svelte';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import StatusChip from '../../patterns/StatusChip.svelte';
  import Button from '../../ui/Button.svelte';
  import SettingsRow from '../../ui/SettingsRow.svelte';

  let { now }: { now: number } = $props();

  let editing = $state(false);
  let draft = $state('');

  const device = $derived(sync.thisDevice);
  const chip = $derived(overallChip(sync.overall, now));
  const ICONS = { installed: Check, neutral: CloudOff, syncing: RefreshCw, warn: CircleAlert, error: CircleAlert };
  const busy = $derived(sync.running);

  function edit(): void {
    draft = device?.name ?? '';
    editing = true;
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!validDeviceName(draft)) return;
    const error = await sync.setDeviceName(draft);
    if (!error) editing = false;
  }
</script>

<SettingsSection title="This device">
  <SettingsRow
    title="Device name"
    icon={Monitor}
    description={`${osLabel(device?.os ?? null)}. Your other devices see this name.`}
  >
    {#snippet control()}
      {#if editing}
        <form onsubmit={save}>
          <input
            bind:value={draft}
            maxlength="64"
            aria-label="Device name"
            aria-invalid={validDeviceName(draft) ? undefined : true}
          />
          <Button variant="ghost" onclick={() => (editing = false)}>Cancel</Button>
          <Button
            variant="primary"
            type="submit"
            disabled={!validDeviceName(draft) || sync.isPending('device-name')}
          >
            Save
          </Button>
        </form>
      {:else}
        <span class="name">{device?.name ?? '…'}</span>
        <Button size="sm" disabled={!device} onclick={edit}>Rename</Button>
      {/if}
    {/snippet}
  </SettingsRow>
  <SettingsRow
    title="Sync"
    icon={RefreshCw}
    description="Keeps your saves, playtime and library the same on every device."
  >
    {#snippet control()}
      <StatusChip tone={chip.tone} icon={ICONS[chip.tone]} label={chip.label} />
      <span class={['spinner', busy && 'spinning']}>
        <Button
          size="sm"
          icon={RefreshCw}
          disabled={busy || sync.remotes.length === 0}
          onclick={() => void sync.syncNow()}
        >
          Sync now
        </Button>
      </span>
    {/snippet}
  </SettingsRow>
</SettingsSection>
{#if sync.errors.device}
  <ProblemRow message={sync.errors.device.message} code={sync.errors.device.code} />
{/if}
{#if sync.errors.sync}
  <ProblemRow message={sync.errors.sync.message} code={sync.errors.sync.code} />
{/if}

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .name {
    font-weight: 600;
  }

  .spinning :global(svg) {
    animation: spin var(--motion-spin) linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
