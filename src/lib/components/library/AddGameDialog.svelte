<script lang="ts">
  import FolderOpen from 'lucide-svelte/icons/folder-open';
  import { api, toEngineError } from '../../api';
  import type { EngineError } from '../../types';
  import { isGame, libraryEdit } from '../../stores/library-edit.svelte';
  import { setupFlow } from '../../stores/setup-flow.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Button from '../ui/Button.svelte';

  let dialog = $state<HTMLDialogElement>();
  let installDir = $state('');
  let title = $state('');
  let canonicalId = $state('');
  let error = $state<EngineError | null>(null);
  let busy = $state(false);
  let autoDetect = $state(true);
  let opener: HTMLElement | null = null;

  export function show(): void {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    installDir = title = canonicalId = '';
    autoDetect = true;
    error = null;
    dialog?.showModal();
  }

  async function browse(): Promise<void> {
    try {
      const picked = await api.pickFolder();
      if (!picked) return;
      installDir = picked;
      if (!title.trim()) title = picked.split(/[/\\]/).filter(Boolean).pop() ?? '';
    } catch (caught) {
      error = toEngineError(caught);
    }
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    busy = true;
    error = null;
    const result = await libraryEdit.addGame({ title, installDir, canonicalId });
    busy = false;
    if (isGame(result)) {
      dialog?.close();
      ui.go({ kind: 'game', id: result.id });
      if (autoDetect) void setupFlow.open(result.id, 'added');
    } else {
      error = result;
    }
  }
</script>

<dialog bind:this={dialog} aria-label="Add game" onclose={() => opener?.focus()}>
  <form onsubmit={submit}>
    <h2>Add a game</h2>
    <p class="muted">Pick the folder the game is already installed in. Nothing in it is changed.</p>
    <label>
      Game folder
      <span class="pick">
        <input bind:value={installDir} type="text" required placeholder="C:\Games\My Game" />
        <Button icon={FolderOpen} onclick={browse}>Browse</Button>
      </span>
    </label>
    <label>
      Title
      <input bind:value={title} type="text" required />
    </label>
    <label>
      Store id (optional)
      <input bind:value={canonicalId} type="text" placeholder="steam:1740300" />
      <small class="muted">Lets a metadata provider find the game. Leave empty for a local game.</small>
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={autoDetect} />
      Auto-detect after adding
    </label>
    {#if error}
      <p class="error" role="alert">{error.message} ({error.code})</p>
    {/if}
    <div class="actions">
      <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
      <Button variant="primary" type="submit" disabled={busy}>Add game</Button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(32rem, 100vw - 2rem);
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
  label {
    display: grid;
    gap: 0.375rem;
  }

  form {
    gap: 0.875rem;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .check input {
    accent-color: var(--accent);
  }

  .pick {
    display: flex;
    gap: 0.5rem;
  }

  .pick input {
    flex: 1;
    min-width: 0;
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
