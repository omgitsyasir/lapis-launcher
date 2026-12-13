<script lang="ts">
  import { api, toEngineError } from '../../api';
  import { parseStoreId } from '../../setup-logic';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import { library } from '../../stores/library.svelte';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';

  let { gameId, fallbackId }: { gameId: string; fallbackId: string } = $props();

  let dialog = $state<HTMLDialogElement>();
  let opener: HTMLElement | null = null;
  let text = $state('');
  let busy = $state(false);
  let error = $state<EngineError | null>(null);

  let parsed = $derived(parseStoreId(text));
  let current = $derived(library.find(gameId));
  let live = $derived(current?.state === 'Running' || current?.state === 'Suspended');

  export function show(): void {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    text = '';
    error = null;
    dialog?.showModal();
  }

  async function relink(): Promise<void> {
    if (!parsed.ok) return;
    busy = true;
    error = null;
    try {
      await api.relinkGame(gameId, parsed.id);
      await library.refresh(gameId);
      // The new id's details replace the old ones; the player's own edits are not touched.
      void libraryEdit.startRefresh(gameId, true);
      dialog?.close();
    } catch (caught) {
      error = toEngineError(caught);
    } finally {
      busy = false;
    }
  }
</script>

<dialog bind:this={dialog} aria-label="Change linked store id" onclose={() => opener?.focus()}>
  <h2>Change linked store id</h2>
  <p class="muted">
    Currently <span class="mono">{current?.canonicalId ?? fallbackId}</span>. The game keeps its saves, playtime and
    your edits; its store details are fetched again for the new id.
  </p>
  <label>
    New store id
    <input type="text" class="mono" placeholder="1245620 or steam:1245620" bind:value={text} />
  </label>
  {#if text.trim()}
    <p class={parsed.ok ? 'muted' : 'error'} role="status">
      {parsed.ok ? `Will link to ${parsed.id}` : parsed.message}
    </p>
  {/if}
  {#if live}
    <p class="error" role="alert">Close the game before changing its id.</p>
  {/if}
  {#if error}
    <p class="error" role="alert">{error.message} <span class="mono">{error.code}</span></p>
  {/if}
  <div class="actions">
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" disabled={!parsed.ok || busy || live} onclick={() => void relink()}>
      {busy ? 'Relinking…' : 'Relink'}
    </Button>
  </div>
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

  dialog > :global(*) {
    margin-top: 0.75rem;
  }

  h2 {
    margin-top: 0;
  }

  label {
    display: grid;
    gap: 0.25rem;
    font-size: 0.8125rem;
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
