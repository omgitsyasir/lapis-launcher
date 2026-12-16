<script lang="ts">
  import { api, toEngineError } from '../../api';
  import type { GameView } from '../../game';
  import { relativeToInstall } from '../../setup-logic';
  import { parseArgs } from '../../launch-args';
  import { library } from '../../stores/library.svelte';
  import type { EngineError } from '../../types';
  import ArgPreview from '../setup/ArgPreview.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  let { game, onclose }: { game: GameView; onclose?: (saved: boolean) => void } = $props();

  let dialog = $state<ReturnType<typeof Dialog>>();
  let executable = $state<string | null>(null);
  let name = $state('Play');
  let args = $state('');
  let busy = $state(false);
  let saved = false;
  let error = $state<EngineError | null>(null);

  export function show(): void {
    executable = null;
    name = 'Play';
    args = '';
    error = null;
    saved = false;
    dialog?.show();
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

<Dialog
  bind:this={dialog}
  size="md"
  title="Set up {game.title}"
  lede="Choose the program that starts this game. It is saved as the game's Play action."
  onclose={() => onclose?.(saved)}
>
  <p class="hint">Install folder</p>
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
    <Notice tone="error" {error} />
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" disabled={!executable || busy} onclick={() => void save()}>
      {busy ? 'Saving…' : 'Save'}
    </Button>
  {/snippet}
</Dialog>

<style>
  .path {
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  label {
    display: grid;
    gap: var(--space-1);
    font-size: var(--text-sm);
  }
</style>
