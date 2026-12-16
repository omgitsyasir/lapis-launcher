<script lang="ts">
  import { api, toEngineError } from '../../api';
  import type { EmulatorSaveDir } from '../../install-types';
  import type { GameView } from '../../game';
  import type { EngineError } from '../../types';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  let { game }: { game: GameView } = $props();

  let dir = $state<EmulatorSaveDir | null>(null);
  let error = $state<EngineError | null>(null);

  const MODES = { perGame: 'Per game', shared: 'Shared (emulator default)' };

  // Read again when the game starts or stops: the first launch makes the folder.
  $effect(() => {
    void game.state;
    api
      .emulatorSaveDir(game.id)
      .then((found) => ((dir = found), (error = null)))
      .catch((caught: unknown) => (error = toEngineError(caught)));
  });

  async function open(): Promise<void> {
    try {
      await api.openEmulatorSaveDir(game.id);
      error = null;
    } catch (caught) {
      error = toEngineError(caught);
    }
  }
</script>

{#if dir}
  <div class="row">
    <span class="hint">Saves folder</span>
    <span class="mono path">{dir.path}</span>
    <span class="hint">{MODES[dir.mode]}</span>
    <Button
      size="sm"
      disabled={!dir.exists}
      title={dir.exists ? undefined : 'Made at the first launch with the emulator'}
      onclick={() => void open()}
    >
      Open
    </Button>
  </div>
  {#if !dir.exists}
    <p class="hint">Made at the first launch with the emulator.</p>
  {/if}
{/if}
{#if error}
  <Notice tone="error" {error} />
{/if}

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    margin-top: var(--space-2);
    font-size: var(--text-sm);
  }

  .path {
    overflow-wrap: anywhere;
  }

  .hint {
    margin-top: var(--space-1);
  }
</style>
