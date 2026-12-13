<script lang="ts">
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import Button from '../ui/Button.svelte';

  let { gameId, ondone }: { gameId: string; ondone: () => void } = $props();

  let dialog = $state<HTMLDialogElement>();
  let opener: HTMLElement | null = null;
  let replace = $state(false);

  export function show(): void {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    replace = false;
    dialog?.showModal();
  }

  async function download(): Promise<void> {
    dialog?.close();
    await libraryEdit.startRefresh(gameId, replace);
    if (libraryEdit.refreshOf(gameId).status === 'done') ondone();
  }
</script>

<dialog bind:this={dialog} aria-label="Download metadata" onclose={() => opener?.focus()}>
  <h2>Download metadata</h2>
  <fieldset>
    <legend class="muted">What to do with the store details</legend>
    <label>
      <input type="radio" name="metadata-mode" checked={!replace} onchange={() => (replace = false)} />
      Fill empty fields only
    </label>
    <label>
      <input type="radio" name="metadata-mode" checked={replace} onchange={() => (replace = true)} />
      Replace store details
    </label>
  </fieldset>
  <p class="muted">Your own edits are always kept.</p>
  <div class="actions">
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" onclick={() => void download()}>Download</Button>
  </div>
</dialog>

<style>
  dialog {
    width: min(26rem, 100vw - 2rem);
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

  fieldset {
    display: grid;
    gap: 0.5rem;
    padding: 0;
    border: 0;
  }

  label {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
  }
</style>
