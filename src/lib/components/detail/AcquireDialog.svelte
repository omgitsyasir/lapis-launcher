<script lang="ts">
  import { api, toEngineError } from '../../api';
  import type { GameView } from '../../game';
  import { acquireRequest, providerLabel } from '../../registry-logic';
  import { activity } from '../../stores/activity.svelte';
  import { providers } from '../../stores/providers.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';

  let { game }: { game: GameView } = $props();

  let dialog = $state<HTMLDialogElement>();
  let chosen = $state<string | null>(null);
  let destination = $state('');
  let busy = $state(false);
  let error = $state<string | null>(null);
  let opener: HTMLElement | null = null;

  // With one source there is nothing to pick.
  let driver = $derived(chosen ?? (providers.acquisition.length === 1 ? providers.acquisition[0].driverKey : null));

  export function show(): void {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    chosen = null;
    destination = '';
    error = null;
    dialog?.showModal();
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

<dialog bind:this={dialog} aria-label="Acquire {game.title}" onclose={() => opener?.focus()}>
  <form onsubmit={(event) => event.preventDefault()}>
    <h2>Acquire {game.title}</h2>
    <fieldset disabled={busy}>
      <legend class="muted">Source</legend>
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
          <p class="muted">No acquisition extension is enabled. Enable one in Extensions.</p>
        {/each}
      </div>
    </fieldset>
    <Card>
      <p class="muted">Install into</p>
      <p class="mono path">{destination || 'No folder chosen'}</p>
      <Button size="sm" disabled={busy} onclick={() => void browse()}>Choose folder…</Button>
    </Card>
    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}
    <div class="actions">
      <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
      <Button variant="primary" disabled={busy || !driver || !destination} onclick={() => void enqueue()}>
        {busy ? 'Queueing…' : 'Enqueue'}
      </Button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(30rem, 100vw - 2rem);
    margin: auto;
    padding: 1.25rem;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  form,
  fieldset {
    display: grid;
    gap: 0.75rem;
  }

  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  .path {
    margin: 0.25rem 0 0.5rem;
    overflow-wrap: anywhere;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
  }
</style>
