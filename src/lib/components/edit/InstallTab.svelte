<script lang="ts">
  import { api, toEngineError } from '../../api';
  import { formatBytes } from '../../format';
  import { toGameView } from '../../game';
  import type { EditDraft } from '../../edit-logic';
  import { library } from '../../stores/library.svelte';
  import { setupFlow } from '../../stores/setup-flow.svelte';
  import type { EngineError, GameEntity } from '../../types';
  import ActionsEditor from '../detail/ActionsEditor.svelte';
  import SaveRulesEditor from '../detail/SaveRulesEditor.svelte';
  import Button from '../ui/Button.svelte';
  import FieldRow from './FieldRow.svelte';

  type Props = { draft: EditDraft; game: GameEntity; onapplied?: () => void };

  let { draft = $bindable(), game, onapplied }: Props = $props();

  let view = $derived(toGameView(game));
  // The dialog holds the game as it was opened; these two change while it is open.
  let current = $derived(library.find(game.id));
  let installDir = $derived(current ? current.installDir : game.installDir);
  let sizeBytes = $derived(current ? current.sizeBytes : game.installSizeBytes);
  let live = $derived(current?.state === 'Running' || current?.state === 'Suspended');

  let busy = $state<'browse' | 'size' | null>(null);
  let error = $state<EngineError | null>(null);
  let autoDetect = $state(true);

  async function run(kind: 'browse' | 'size', work: () => Promise<unknown>): Promise<void> {
    busy = kind;
    error = null;
    try {
      await work();
      await library.refresh(game.id);
    } catch (caught) {
      error = toEngineError(caught);
    } finally {
      busy = null;
    }
  }

  async function browse(): Promise<void> {
    let changed = false;
    await run('browse', async () => {
      const picked = await api.pickFolder();
      if (picked) {
        await api.setInstallDir(game.id, picked);
        changed = true;
      }
    });
    if (changed && autoDetect && !error && (await setupFlow.open(game.id, 'folderChanged'))) onapplied?.();
  }
  const calculate = () => run('size', () => api.recalculateInstallSize(game.id));
</script>

<div class="stack">
  <FieldRow label="Installation folder" id="edit-install-dir">
    <input id="edit-install-dir" class="mono" type="text" readonly value={installDir ?? 'Not set'} />
    <Button disabled={busy !== null || live} onclick={() => void browse()}>Browse…</Button>
  </FieldRow>
  <label class="check">
    <input type="checkbox" bind:checked={autoDetect} />
    Auto-detect after changing the folder
  </label>
  <FieldRow label="Install size" id="edit-install-size">
    <input
      id="edit-install-size"
      class="mono"
      type="text"
      readonly
      value={sizeBytes === null ? 'Unknown' : formatBytes(sizeBytes)}
    />
    <Button disabled={busy !== null || installDir === null} onclick={() => void calculate()}>
      {busy === 'size' ? 'Calculating…' : 'Calculate'}
    </Button>
  </FieldRow>
  {#if error}
    <p class="error" role="alert">{error.message} <span class="mono">{error.code}</span></p>
  {/if}
  <ActionsEditor game={view} embedded bind:value={draft.actions} />
  <SaveRulesEditor game={view} embedded bind:value={draft.savePaths} />
</div>

<style>
  .stack {
    display: grid;
    gap: 0.75rem;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.8125rem;
  }

  .check input {
    accent-color: var(--accent);
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
