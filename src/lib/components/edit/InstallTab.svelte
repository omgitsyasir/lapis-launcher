<script lang="ts">
  import { formatBytes } from '../../format';
  import { toGameView } from '../../game';
  import type { EditDraft } from '../../edit-logic';
  import type { GameEntity } from '../../types';
  import ActionsEditor from '../detail/ActionsEditor.svelte';
  import SaveRulesEditor from '../detail/SaveRulesEditor.svelte';
  import Button from '../ui/Button.svelte';
  import FieldRow from './FieldRow.svelte';

  type Props = { draft: EditDraft; game: GameEntity };

  let { draft = $bindable(), game }: Props = $props();

  let view = $derived(toGameView(game));
</script>

<div class="stack">
  <FieldRow label="Installation folder" id="edit-install-dir">
    <input id="edit-install-dir" class="mono" type="text" readonly value={game.installDir ?? 'Not set'} />
    <Button disabled title="Available after update">Browse…</Button>
  </FieldRow>
  <FieldRow label="Install size" id="edit-install-size">
    <input
      id="edit-install-size"
      class="mono"
      type="text"
      readonly
      value={game.installSizeBytes === null ? 'Unknown' : formatBytes(game.installSizeBytes)}
    />
    <Button disabled title="Available after update">Calculate</Button>
  </FieldRow>
  <ActionsEditor game={view} embedded bind:value={draft.actions} />
  <SaveRulesEditor game={view} embedded bind:value={draft.savePaths} />
</div>

<style>
  .stack {
    display: grid;
    gap: 0.75rem;
  }
</style>
