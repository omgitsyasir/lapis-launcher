<script lang="ts">
  import { api, toEngineError } from '../../api';
  import type { GameView } from '../../game';
  import { acquireRequest, providerLabel } from '../../registry-logic';
  import { activity } from '../../stores/activity.svelte';
  import { providers } from '../../stores/providers.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';

  let { game }: { game: GameView } = $props();

  let dialog = $state<ReturnType<typeof Dialog>>();
  let chosen = $state<string | null>(null);
  let destination = $state('');
  let busy = $state(false);
  let error = $state<string | null>(null);

  // With one source there is nothing to pick.
  let driver = $derived(chosen ?? (providers.acquisition.length === 1 ? providers.acquisition[0].driverKey : null));

  export function show(): void {
    chosen = null;
    destination = '';
    error = null;
    dialog?.show();
  }

  async function browse(): Promise<void> {
    try {
      const picked = await api.pickFolder();
      if (picked) destination = picked;
    } catch (caught) {
      error = toEngineError(caught).message;
    }
  }

  async function enqueue(): Promise<void> {
    if (!driver || busy) return;
    busy = true;
    error = null;
    try {
      const result = await api.enqueueTransfer(acquireRequest(game, driver, destination));
      activity.add(
        'info', 'transfers',
        result.alreadyActive ? `${game.title} is already queued` : `Queued ${game.title} for download`,
      );
      dialog?.close();
      ui.openDrawer('transfers');
    } catch (caught) {
      error = toEngineError(caught).message;
    } finally {
      busy = false;
    }
  }
</script>

<Dialog bind:this={dialog} size="sm" title="Acquire {game.title}">
  <fieldset disabled={busy}>
    <legend>Source</legend>
    <div class="row" role="group" aria-label="Source">
      {#each providers.acquisition as provider (provider.key)}
        <Button
          size="sm"
          variant={provider.driverKey === driver ? 'primary' : 'secondary'}
          aria-pressed={provider.driverKey === driver}
          onclick={() => (chosen = provider.driverKey)}
        >
          {providerLabel(provider.driverKey)}
        </Button>
      {:else}
        <EmptyState text="No acquisition extension is enabled. Enable one in Extensions." />
      {/each}
    </div>
  </fieldset>
  <Card>
    <p class="muted">Install into</p>
    <p class="mono path">{destination || 'No folder chosen'}</p>
    <Button size="sm" disabled={busy} onclick={() => void browse()}>Choose folder…</Button>
  </Card>
  {#if error}
    <Notice tone="error">{error}</Notice>
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" disabled={busy || !driver || !destination} onclick={() => void enqueue()}>
      {busy ? 'Queueing…' : 'Enqueue'}
    </Button>
  {/snippet}
</Dialog>

<style>
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .path {
    margin: var(--space-1) 0 var(--space-2);
    overflow-wrap: anywhere;
  }

  legend {
    padding: 0;
    font-family: var(--font-heading);
    font-size: 0.9375rem;
    font-weight: 600;
    line-height: 1.2;
  }
</style>
