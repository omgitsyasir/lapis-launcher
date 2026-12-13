<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { api, toEngineError } from '../../api';
  import type { SavePathRule } from '../../edit-types';
  import type { GameView } from '../../game';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import SaveRuleRow from './SaveRuleRow.svelte';

  type Props = { game: GameView; value?: SavePathRule[]; embedded?: boolean };

  // Embedded, the list is the dialog's draft and the dialog saves it.
  let { game, value = $bindable([]), embedded = false }: Props = $props();

  let error = $state<EngineError | null>(null);
  let saved = $state(false);
  let busy = $state(false);
  let blocked = $derived(game.state === 'Running' || game.state === 'Suspended' || busy);

  $effect(() => {
    if (embedded) return;
    void game.id;
    void api.getGame(game.id).then((found) => {
      value = structuredClone(found?.savePaths ?? []);
    });
  });

  function add(): void {
    saved = false;
    value.push({
      path: '', kind: 'File', os: [], workingDir: null, isRegex: false, include: [],
      recursive: false, store: null,
    });
  }

  async function save(): Promise<void> {
    busy = true;
    error = null;
    saved = false;
    try {
      await api.setGameSavePaths(game.id, $state.snapshot(value));
      saved = true;
    } catch (caught) {
      error = toEngineError(caught);
    }
    busy = false;
  }
</script>

<Card>
  <div class="head">
    <h2>Save path rules</h2>
    <Button size="sm" icon={Plus} disabled={blocked} onclick={add}>Add rule</Button>
  </div>
  <p class="muted">
    Tokens such as <span class="mono">{'{InstallDir}'}</span> and <span class="mono">%APPDATA%</span> are
    filled in per computer.
  </p>
  <ul>
    {#each value as _, index (index)}
      <SaveRuleRow bind:rule={value[index]} {index} onremove={() => value.splice(index, 1)} />
    {:else}
      <li class="muted">No rules. Saves are not backed up for this game.</li>
    {/each}
  </ul>
  {#if error}
    <p class="error" role="alert">{error.message} ({error.code})</p>
  {/if}
  {#if !embedded}
    <div class="foot">
      {#if saved}<span class="muted" role="status">Saved.</span>{/if}
      <Button variant="primary" size="sm" disabled={blocked} onclick={save}>Save rules</Button>
    </div>
  {/if}
</Card>

<style>
  .head,
  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
  }

  .foot {
    justify-content: flex-end;
    margin-top: 0.5rem;
  }

  .error {
    margin-top: 0.5rem;
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
