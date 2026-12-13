<script lang="ts">
  import FolderOpen from 'lucide-svelte/icons/folder-open';
  import { api, toEngineError } from '../../api';
  import { formatBytes } from '../../format';
  import { describeP2pError, p2pErrorText } from '../../p2p-errors';
  import type { IncomingOffer } from '../../p2p-types';
  import { p2pOffers } from '../../stores/p2p-offers.svelte';
  import { ui } from '../../stores/ui.svelte';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';

  let { offer }: { offer: IncomingOffer } = $props();

  let folder = $state('');
  let pickError = $state<EngineError | null>(null);

  let summary = $derived(offer.summary);
  let busy = $derived(p2pOffers.isPending(offer.offerId));
  let failure = $derived(p2pOffers.errors[offer.offerId] ?? null);
  let progress = $derived(p2pOffers.progress[offer.offerId]);
  let noun = $derived(offer.kind === 'game' ? 'a game' : 'an extension');

  async function browse(): Promise<void> {
    pickError = null;
    try {
      folder = (await api.pickLibraryFolder()) ?? folder;
    } catch (caught) {
      pickError = toEngineError(caught);
    }
  }
</script>

<li>
  <h3>{offer.from.name} offers {noun}</h3>
  {#if offer.state === 'invalid'}
    <p role="alert">
      This offer is invalid.
      <span class="mono muted">{offer.error?.code ?? 'p2p.bad-offer'}</span>
    </p>
    <div class="buttons">
      <Button size="sm" disabled={busy} onclick={() => void p2pOffers.decline(offer.offerId)}>Dismiss</Button>
    </div>
  {:else}
    {#if summary}
      <p>
        {#if offer.kind === 'game'}
          <strong>{summary.title ?? 'Unnamed game'}</strong>
          {#if summary.sizeBytes !== undefined}
            <span class="muted">{formatBytes(summary.sizeBytes)}</span>
          {/if}
        {:else}
          <strong>{summary.displayName ?? summary.id}</strong>
          <span class="mono muted">{summary.id} {summary.version}</span>
        {/if}
      </p>
      {#if offer.kind === 'extension' && summary.publisherKey}
        <p class="key mono muted">Publisher key {summary.publisherKey}</p>
      {/if}
    {/if}
    <p class="muted">From {offer.from.name}</p>

    {#if offer.state === 'pending'}
      <div class="buttons">
        <Button size="sm" variant="primary" disabled={busy} onclick={() => void p2pOffers.accept(offer.offerId)}>
          Accept
        </Button>
        <Button size="sm" disabled={busy} onclick={() => void p2pOffers.decline(offer.offerId)}>Decline</Button>
      </div>
    {:else if offer.state === 'receiving'}
      <Pill tone="warn">Receiving</Pill>
      {#if offer.kind === 'extension' && progress}
        <progress max={progress.total} value={progress.done} aria-label="Receiving progress"></progress>
        <p class="mono muted">{formatBytes(progress.done)} / {formatBytes(progress.total)}</p>
      {:else}
        <progress aria-label="Receiving"></progress>
      {/if}
    {:else if offer.state === 'ready' && offer.kind === 'game'}
      <div class="pick">
        <input bind:value={folder} placeholder="Library folder" aria-label="Library folder" />
        <Button icon={FolderOpen} onclick={browse}>Browse</Button>
        <Button variant="primary" disabled={busy || !folder.trim()} onclick={() => void p2pOffers.installGame(offer.offerId, folder.trim())}>
          Install
        </Button>
      </div>
    {:else if offer.state === 'ready'}
      <p class="muted">Installing asks you to trust its publisher and approve it. It stays disabled until you enable it.</p>
      <div class="buttons">
        <Button variant="primary" disabled={busy} onclick={() => void p2pOffers.installExtension(offer.offerId)}>
          Install
        </Button>
        <Button size="sm" disabled={busy} onclick={() => void p2pOffers.decline(offer.offerId)}>Decline</Button>
      </div>
    {:else if offer.state === 'installing'}
      <Pill tone="warn">Installing</Pill>
      {#if offer.kind === 'extension' && progress}
        <progress max={progress.total} value={progress.done} aria-label="Install progress"></progress>
      {/if}
    {:else if offer.state === 'done'}
      <Pill tone="installed">Done</Pill>
      {#if offer.kind === 'game'}
        <Button size="sm" onclick={() => ui.openDrawer('transfers')}>See Transfers</Button>
      {:else}
        <Button size="sm" onclick={() => ui.go({ kind: 'extensions' })}>Open Extensions</Button>
      {/if}
    {:else if offer.state === 'failed'}
      <p class="error" role="alert">
        {offer.error ? describeP2pError(offer.error) : 'The offer failed.'}
      </p>
      <div class="buttons">
        <Button size="sm" disabled={busy} onclick={() => void p2pOffers.decline(offer.offerId)}>Dismiss</Button>
      </div>
    {/if}
    {#if offer.state === 'ready' && offer.kind === 'game' && (pickError || failure)}
      <p class="error" role="alert">{p2pErrorText(pickError ?? failure)}</p>
    {:else if failure}
      <p class="error" role="alert">{p2pErrorText(failure)}</p>
    {/if}
  {/if}
</li>

<style>
  li {
    padding-top: 0.625rem;
    border-top: 1px solid var(--border-subtle);
  }

  p {
    margin: 0.25rem 0;
    overflow-wrap: anywhere;
  }

  .buttons,
  .pick {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-top: 0.375rem;
  }

  .pick input {
    flex: 1 1 14rem;
    min-width: 0;
  }

  progress {
    display: block;
    width: 100%;
    margin: 0.375rem 0;
  }

  .error {
    color: var(--status-error);
  }
</style>
