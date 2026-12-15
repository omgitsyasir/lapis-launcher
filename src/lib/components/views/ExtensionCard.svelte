<script lang="ts">
  import ArrowUpCircle from 'lucide-svelte/icons/circle-arrow-up';
  import { canUninstall, permissionLines, sourceLabel } from '../../extension-sections';
  import { extensionConfig } from '../../stores/extension-config.svelte';
  import { extensionInstalls } from '../../stores/extension-installs.svelte';
  import { extensions } from '../../stores/extensions.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import type { InstalledExtension } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import ExtensionConfigForm from './ExtensionConfigForm.svelte';
  import SendDialog from './SendDialog.svelte';

  let { extension }: { extension: InstalledExtension } = $props();

  let update = $derived(extensionInstalls.updates[extension.id]);
  let updating = $derived(extensionInstalls.isPending(extensionInstalls.updateKey(extension.id)));
  let usable = $derived(extensions.canEnable(extension));
  let sendDialog = $state<ReturnType<typeof SendDialog>>();
  let sendable = $derived(p2p.running && extension.problem === null);
  let confirming = $state(false);
  let settingsOpen = $state(false);
  let hasSettings = $derived(extensionConfig.hasSettings(extension.id));

  // The schema decides whether the card offers settings, so every card reads it.
  $effect(() => {
    if (!extensionConfig.has(extension.id)) void extensionConfig.load(extension.id);
  });

  async function remove(): Promise<void> {
    await extensions.uninstall(extension.id);
    confirming = false;
  }
</script>

<Card as="li">
  <div class="title">
    <h2>{extension.displayName}</h2>
    {#if usable || extension.enabled}
      <Toggle
        checked={extension.enabled}
        label="Enable {extension.displayName}"
        onchange={(enabled) => void extensions.setEnabled(extension.id, enabled)}
      />
    {/if}
  </div>
  <p class="mono muted">{extension.id} {extension.version}</p>
  <p>
    <Pill tone={extension.enabled ? 'installed' : 'neutral'}>
      {extension.enabled ? 'Enabled' : 'Disabled'}
    </Pill>
    <Pill>{sourceLabel(extension.source)}</Pill>
    <Pill>{extension.kind}</Pill>
    {#if update?.available}
      <Pill tone="accent">Update {update.latestTag}</Pill>
    {/if}
  </p>
  <ul class="muted">
    {#each permissionLines(extension) as line (line)}
      <li>{line}</li>
    {/each}
  </ul>
  {#if extension.problem}
    <p class="muted">{extension.problem}</p>
  {/if}
  <div class="buttons">
    {#if canUninstall(extension)}
      {#if confirming}
        <Button size="sm" variant="primary" disabled={extensions.busy} onclick={() => void remove()}>
          Confirm uninstall
        </Button>
        <Button size="sm" variant="ghost" onclick={() => (confirming = false)}>Cancel</Button>
      {:else}
        <Button size="sm" disabled={extensions.busy} onclick={() => (confirming = true)}>
          Uninstall
        </Button>
      {/if}
    {/if}
    {#if hasSettings}
      <Button size="sm" aria-expanded={settingsOpen} onclick={() => (settingsOpen = !settingsOpen)}>
        Settings
      </Button>
    {/if}
    {#if sendable}
      <Button size="sm" onclick={() => sendDialog?.show()}>Send to friend</Button>
    {/if}
    {#if update?.available}
      <Button
        size="sm"
        variant="primary"
        icon={ArrowUpCircle}
        disabled={updating}
        onclick={() => void extensionInstalls.update(extension.id)}
      >
        {updating ? 'Updating…' : 'Update'}
      </Button>
    {/if}
  </div>
  {#if hasSettings && settingsOpen}
    <div class="settings">
      <ExtensionConfigForm id={extension.id} />
    </div>
  {/if}
  {#if sendable}
    <SendDialog
      bind:this={sendDialog}
      target={{ kind: 'extension', id: extension.id, title: extension.displayName }}
    />
  {/if}
</Card>

<style>
  .title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
  }

  h2 {
    font-size: 0.9375rem;
    overflow-wrap: anywhere;
  }

  p {
    margin: 0.375rem 0;
    overflow-wrap: anywhere;
  }

  ul {
    margin: 0.375rem 0;
    padding-left: 1.125rem;
    font-size: 0.8125rem;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
  }

  .settings {
    margin-top: 0.75rem;
    padding-top: 0.25rem;
    border-top: 1px solid var(--border-subtle);
  }
</style>
