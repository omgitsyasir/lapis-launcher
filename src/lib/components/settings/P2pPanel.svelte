<script lang="ts">
  import { onMount } from 'svelte';
  import { copyText, p2pStatusPill } from '../../p2p-status';
  import { p2pErrorText } from '../../p2p-errors';
  import { extensions } from '../../stores/extensions.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import { sync } from '../../stores/sync.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import Network from 'lucide-svelte/icons/network';
  import Activity from 'lucide-svelte/icons/activity';
  import MonitorSmartphone from 'lucide-svelte/icons/monitor-smartphone';
  import Smartphone from 'lucide-svelte/icons/smartphone';
  import Hash from 'lucide-svelte/icons/hash';
  import Tag from 'lucide-svelte/icons/tag';
  import UserX from 'lucide-svelte/icons/user-x';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Notice from '../patterns/Notice.svelte';

  let name = $state('');
  let forgetting = $state(false);

  let status = $derived(p2p.status);
  let installed = $derived(status?.installed ?? false);
  let enabled = $derived(status?.enabled ?? false);
  let extension = $derived(extensions.overview.extensions.find((item) => item.id === 'lapis-p2p'));
  let usable = $derived(extension !== undefined && extensions.canEnable(extension));
  let shown = $derived(p2pStatusPill(status));

  onMount(() => {
    void p2p.refreshStatus().catch(() => undefined);
    void extensions.reread();
  });

  // Follows the device name the service reports, until the person types.
  $effect(() => {
    name = status?.deviceName ?? '';
  });

  function toCatalog(): void {
    ui.settingsOpen = false;
    ui.go({ kind: 'extensions' });
  }
</script>

<SettingsSection title="Service">
  <SettingsRow
    title="Peer-to-peer"
    icon={Network}
    description="Pair with friends and send them games and extensions. Your own devices are in Devices & sync. This runs a background network service."
  >
    {#snippet control()}
      {#if !installed}
        <Button onclick={toCatalog}>Get it in Extensions</Button>
      {:else if !enabled && !usable}
        <Button onclick={toCatalog}>Enable it in Extensions</Button>
      {:else}
        <Toggle
          checked={enabled}
          label="Enable peer-to-peer"
          onchange={(next) => void p2p.setEnabled(next)}
        />
      {/if}
    {/snippet}
  </SettingsRow>
  <SettingsRow
    title="Your own devices"
    icon={MonitorSmartphone}
    description="Linking your own computers and handhelds is separate from friends. It lives in Devices & sync."
  >
    {#snippet control()}
      <Button onclick={() => sync.openSettings()}>Open Devices & sync</Button>
    {/snippet}
  </SettingsRow>
  <SettingsRow title="Status" icon={Activity} description={status?.detail ?? 'Whether the service is running.'}>
    {#snippet control()}
      <Pill tone={shown.tone}>{shown.label}</Pill>
      {#if status?.state === 'failed'}
        <Button disabled={p2p.isPending('retry')} onclick={() => void p2p.retry()}>Retry</Button>
      {/if}
    {/snippet}
  </SettingsRow>
</SettingsSection>
{#if installed && !enabled && !usable && extension?.problem}
  <div class="problem"><ProblemRow message={extension.problem} /></div>
{/if}

{#if p2p.running}
  <SettingsSection title="This device">
    <SettingsRow title="Device name" icon={Smartphone} description="What your friends see.">
      {#snippet control()}
        <form
          onsubmit={(event) => {
            event.preventDefault();
            void p2p.setDeviceName(name);
          }}
        >
          <input bind:value={name} required aria-label="Device name" />
          <Button variant="primary" type="submit" disabled={p2p.isPending('name') || !name.trim()}>Save</Button>
        </form>
      {/snippet}
    </SettingsRow>
    <SettingsRow title="Device id" icon={Hash} description="Identifies this device to your friends.">
      {#snippet control()}
        <span class="mono">{status?.deviceId}</span>
        <Button size="sm" onclick={() => copyText(status?.deviceId ?? '')}>Copy</Button>
      {/snippet}
    </SettingsRow>
    <SettingsRow title="Version" icon={Tag} description="The version of the peer-to-peer service.">
      {#snippet control()}
        <span class="mono">{status?.version ?? 'unknown'}</span>
      {/snippet}
    </SettingsRow>
  </SettingsSection>
{/if}

{#if installed && !enabled}
  <SettingsSection title="Reset">
    <SettingsRow
      title="Forget this device"
      icon={UserX}
      description="Gives this device a new identity. Your friends must pair again."
    >
      {#snippet control()}
        {#if forgetting}
          <Button
            variant="primary"
            disabled={p2p.isPending('forget')}
            onclick={async () => {
              await p2p.forgetDevice();
              forgetting = false;
            }}
          >
            Confirm
          </Button>
          <Button onclick={() => (forgetting = false)}>Cancel</Button>
        {:else}
          <Button onclick={() => (forgetting = true)}>Forget this device</Button>
        {/if}
      {/snippet}
    </SettingsRow>
  </SettingsSection>
{/if}
{#if p2p.error}
  <Notice tone="error">{p2pErrorText(p2p.error)}</Notice>
{/if}

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .problem {
    margin-bottom: var(--space-5);
  }
</style>
