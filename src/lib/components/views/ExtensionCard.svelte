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

  /** Approval waits for a second click on the same button. */
  let confirming = $state(false);

  let update = $derived(extensionInstalls.updates[extension.id]);
  let updating = $derived(extensionInstalls.isPending(extensionInstalls.updateKey(extension.id)));
  let usable = $derived(extensions.canEnable(extension));
  let untrusted = $derived(
    extension.approval === 'refused' &&
      extension.publisherKey !== null &&
      !extensions.isTrusted(extension.publisherKey),
  );
  let sendDialog = $state<ReturnType<typeof SendDialog>>();
  let sendable = $derived(
    p2p.running && (extension.approval === 'approved' || extension.approval === 'notRequired'),
  );
  let approvable = $derived(extension.approval === 'needed' || extension.approval === 'changed');

  const APPROVAL: Record<InstalledExtension['approval'], { label: string; tone: 'installed' | 'warn' | 'error' | 'neutral' }> = {
    approved: { label: 'Approved', tone: 'installed' },
    notRequired: { label: 'Data only', tone: 'neutral' },
    needed: { label: 'Needs approval', tone: 'warn' },
    changed: { label: 'Changed since approved', tone: 'warn' },
    refused: { label: 'Not usable', tone: 'error' },
  };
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
    <Pill tone={APPROVAL[extension.approval].tone}>{APPROVAL[extension.approval].label}</Pill>
    <Pill>{extension.kind}</Pill>
    {#if update?.available}
      <Pill tone="accent">Update {update.latestTag}</Pill>
    {/if}
  </p>
  {#if extension.approval === 'changed'}
    <p>This is not the build you approved. Check it again before it can run.</p>
  {/if}
  {#if extension.problem}
    <p class="muted">{extension.problem}</p>
  {/if}
  {#if !usable && !extension.enabled}
    <p class="muted">It cannot be enabled until it is approved.</p>
  {/if}

  {#if confirming && approvable}
    {#if extension.isExecutable}
      <p>This program will run with your own user rights. It is not sandboxed.</p>
    {/if}
    <div class="buttons">
      <Button
        size="sm"
        variant="primary"
        disabled={extensions.busy}
        onclick={() => {
          confirming = false;
          void extensions.approve(extension.id, extension.version);
        }}
      >
        Confirm approval
      </Button>
      <Button size="sm" onclick={() => (confirming = false)}>Cancel</Button>
    </div>
  {:else}
    <div class="buttons">
      {#if untrusted}
        <Button size="sm" onclick={() => void extensionInstalls.openTrust(extension)}>
          Trust publisher…
        </Button>
      {/if}
      {#if approvable}
        <Button size="sm" disabled={extensions.busy} onclick={() => (confirming = true)}>
          Approve this version
        </Button>
      {/if}
      {#if extension.approval === 'approved' && extension.isExecutable}
        <Button
          size="sm"
          disabled={extensions.busy}
          onclick={() => void extensions.revoke(extension.id, extension.version)}
        >
          Revoke approval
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

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
  }
</style>
