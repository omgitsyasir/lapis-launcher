<script lang="ts">
  import { onMount } from 'svelte';
  import { copyText, P2P_STATUS } from '../../p2p-status';
  import { p2pErrorText } from '../../p2p-errors';
  import { extensions } from '../../stores/extensions.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';

  let name = $state('');
  let forgetting = $state(false);

  let status = $derived(p2p.status);
  let installed = $derived(status?.installed ?? false);
  let enabled = $derived(status?.enabled ?? false);
  let extension = $derived(extensions.overview.extensions.find((item) => item.id === 'lapis-p2p'));
  let usable = $derived(extension !== undefined && extensions.canEnable(extension));
  let shown = $derived(P2P_STATUS[status?.state ?? 'unavailable']);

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

<SettingsRow
  title="Peer-to-peer"
  description="Pair with friends and send games and extensions between your devices. This runs a background network service."
>
  {#snippet control()}
    {#if !installed}
      <Button onclick={toCatalog}>Get it in Extensions</Button>
    {:else if !enabled && !usable}
      <Button onclick={toCatalog}>Approve it in Extensions</Button>
    {:else}
      <Toggle
        checked={enabled}
        label="Enable peer-to-peer"
        onchange={(next) => void p2p.setEnabled(next)}
      />
    {/if}
  {/snippet}
</SettingsRow>
{#if installed && !enabled && !usable && extension?.problem}
  <p class="muted">{extension.problem}</p>
{/if}

<SettingsRow title="Status" description={status?.detail ?? undefined}>
  {#snippet control()}
    <Pill tone={shown.tone}>{shown.label}</Pill>
    {#if status?.state === 'failed'}
      <Button disabled={p2p.isPending('retry')} onclick={() => void p2p.retry()}>Retry</Button>
    {/if}
  {/snippet}
</SettingsRow>

{#if p2p.running}
  <SettingsRow title="Device name" description="What your friends see.">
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
  <SettingsRow title="Device id">
    {#snippet control()}
      <span class="mono">{status?.deviceId}</span>
      <Button size="sm" onclick={() => copyText(status?.deviceId ?? '')}>Copy</Button>
    {/snippet}
  </SettingsRow>
  <SettingsRow title="Version">
    {#snippet control()}
      <span class="mono">{status?.version ?? 'unknown'}</span>
    {/snippet}
  </SettingsRow>
{/if}

{#if installed && !enabled}
  <SettingsRow
    title="Forget this device"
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
{/if}
{#if p2p.error}
  <p class="error" role="alert">{p2pErrorText(p2p.error)}</p>
{/if}

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  p {
    margin-top: 0.5rem;
  }

  .error {
    color: var(--status-error);
  }
</style>
