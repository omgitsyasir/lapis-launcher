<script lang="ts">
  import { api, toEngineError } from '../../api';
  import { friendly } from '../../play-errors';
  import type { EmulatorSaveDir } from '../../install-types';
  import type { GameView } from '../../game';
  import type { EngineError } from '../../types';
  import FolderOpen from 'lucide-svelte/icons/folder-open';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import Button from '../ui/Button.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';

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

{#if dir || error}
  <div class="block">
    {#if dir}
      <SettingsRow
        icon={FolderOpen}
        title="Emulator saves"
        description="{MODES[dir.mode]}: {dir.path}{dir.exists ? '' : '. Made at the first launch with the emulator.'}"
      >
        {#snippet control()}
          <Button
            size="sm"
            disabled={!dir?.exists}
            title={dir?.exists ? undefined : 'Made at the first launch with the emulator'}
            onclick={() => void open()}
          >
            Open folder
          </Button>
        {/snippet}
      </SettingsRow>
    {/if}
    {#if error}
      <div class="pad"><ProblemRow message={friendly(error)} code={error.code} detail={error.message} /></div>
    {/if}
  </div>
{/if}

<style>
  .block:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }

  .pad {
    padding: var(--space-2) var(--space-4) var(--space-3);
  }
</style>
