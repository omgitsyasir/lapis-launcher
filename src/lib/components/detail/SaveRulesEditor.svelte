<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { api, toEngineError } from '../../api';
  import type { SavePathRule } from '../../edit-types';
  import type { GameView } from '../../game';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import SaveRuleRow from './SaveRuleRow.svelte';

  let { game }: { game: GameView } = $props();

  let rules = $state<SavePathRule[]>([]);
  let error = $state<EngineError | null>(null);
  let saved = $state(false);
  let busy = $state(false);
  let blocked = $derived(game.state === 'Running' || game.state === 'Suspended' || busy);

  $effect(() => {
    void game.id;
    void api.getGame(game.id).then((found) => {
      rules = structuredClone(found?.savePaths ?? []);
    });
  });

  function add(): void {
    saved = false;
    rules.push({
      path: '', kind: 'File', os: [], workingDir: null, isRegex: false, include: [],
      recursive: false, store: null,
    });
  }

  async function save(): Promise<void> {
    busy = true;
    error = null;
    saved = false;
    try {
      await api.setGameSavePaths(game.id, $state.snapshot(rules));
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
    {#each rules as _, index (index)}
      <SaveRuleRow bind:rule={rules[index]} {index} onremove={() => rules.splice(index, 1)} />
    {:else}
      <li class="muted">No rules. Saves are not backed up for this game.</li>
    {/each}
  </ul>
  {#if error}
    <p class="error" role="alert">{error.message} ({error.code})</p>
  {/if}
  <div class="foot">
    {#if saved}<span class="muted" role="status">Saved.</span>{/if}
    <Button variant="primary" size="sm" disabled={blocked} onclick={save}>Save rules</Button>
  </div>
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
