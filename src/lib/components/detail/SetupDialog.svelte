<script lang="ts">
  import { api, toEngineError } from '../../api';
  import type { GameView } from '../../game';
  import { relativeToInstall } from '../../setup-logic';
  import { parseArgs } from '../../launch-args';
  import { library } from '../../stores/library.svelte';
  import type { EngineError } from '../../types';
  import ArgPreview from '../setup/ArgPreview.svelte';
  import Button from '../ui/Button.svelte';

  let { game, onclose }: { game: GameView; onclose?: (saved: boolean) => void } = $props();

  let dialog = $state<HTMLDialogElement>();
  let opener: HTMLElement | null = null;
  let executable = $state<string | null>(null);
  let name = $state('Play');
  let args = $state('');
  let busy = $state(false);
  let saved = false;
  let error = $state<EngineError | null>(null);

  export function show(): void {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    executable = null;
    name = 'Play';
    args = '';
    error = null;
    saved = false;
    dialog?.showModal();
  }

  async function choose(): Promise<void> {
    try {
      const picked = await api.pickExecutable(game.installDir);
      if (picked) executable = relativeToInstall(game.installDir, picked);
    } catch (caught) {
      error = toEngineError(caught);
    }
  }

  async function save(): Promise<void> {
    if (!executable) return;
    busy = true;
    error = null;
    try {
      const current = (await api.getGame(game.id))?.actions ?? [];
      const action = {
        name: name.trim() || 'Play',
        executable,
        arguments: parseArgs(args),
        workingDir: null,
        isPrimary: true,
        os: [],
        arch: null,
        kind: 'game' as const,
      };
      await api.setGameActions(game.id, [...current.map((item) => ({ ...item, isPrimary: false })), action]);
      await library.refresh(game.id);
      saved = true;
      dialog?.close();
    } catch (caught) {
      error = toEngineError(caught);
    } finally {
      busy = false;
    }
  }
</script>

<dialog bind:this={dialog} aria-label="Set up {game.title}" onclose={() => {
  opener?.focus();
  onclose?.(saved);
}}>
  <h2>Set up {game.title}</h2>
  <p class="muted">Choose the program that starts this game. It is saved as the game's Play action.</p>
  <p class="label muted">Install folder</p>
  <p class="mono path">{game.installDir ?? 'Not set'}</p>
  <div class="row">
    <Button onclick={() => void choose()}>Choose executable…</Button>
    <span class="mono path">{executable ?? 'Nothing chosen'}</span>
  </div>
  <label>
    Name
    <input type="text" bind:value={name} />
  </label>
  <label>
    Arguments (optional)
    <input type="text" class="mono" bind:value={args} />
  </label>
  <ArgPreview text={args} />
  {#if error}
    <p class="error" role="alert">{error.message} <span class="mono">{error.code}</span></p>
  {/if}
  <div class="actions">
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" disabled={!executable || busy} onclick={() => void save()}>
      {busy ? 'Saving…' : 'Save'}
    </Button>
  </div>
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

  dialog > :global(*) {
    margin-top: 0.75rem;
  }

  h2 {
    margin-top: 0;
  }

  .label {
    font-size: 0.8125rem;
  }

  .path {
    overflow-wrap: anywhere;
    font-size: 0.8125rem;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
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
