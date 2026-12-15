<script lang="ts">
  import ArrowUpCircle from 'lucide-svelte/icons/circle-arrow-up';
  import { extensionInstalls } from '../../stores/extension-installs.svelte';
  import { extensions } from '../../stores/extensions.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import type { InstalledExtension } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import SendDialog from './SendDialog.svelte';

  let { extension }: { extension: InstalledExtension } = $props();

  let update = $derived(extensionInstalls.updates[extension.id]);
  let updating = $derived(extensionInstalls.isPending(extensionInstalls.updateKey(extension.id)));
  let usable = $derived(extensions.canEnable(extension));
  let sendDialog = $state<ReturnType<typeof SendDialog>>();
  let sendable = $derived(p2p.running && extension.problem === null);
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
    <Pill>{extension.kind}</Pill>
    {#if update?.available}
      <Pill tone="accent">Update {update.latestTag}</Pill>
    {/if}
  </p>
  {#if extension.problem}
    <p class="muted">{extension.problem}</p>
  {/if}
  <div class="buttons">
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

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
  }
</style>
