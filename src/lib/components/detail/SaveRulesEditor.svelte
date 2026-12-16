<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { api, toEngineError } from '../../api';
  import type { SavePathRule } from '../../edit-types';
  import type { GameView } from '../../game';
  import type { EngineError } from '../../types';
  import { firstWidePath, refusalRow, ruleProblem } from '../../save-rule-logic';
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

  // Stored rules are never checked on load: core keeps them and refuses one only when it is
  // sent again. A row is hinted only when it is new or edited, or after core refused a save.
  const keyOf = (rule: SavePathRule): string => JSON.stringify(rule);
  let loadedKeys = $state.raw(new Set<string>());
  // Core's too-wide refusal and the path it was about; it follows that row only while the path
  // is unchanged.
  let refused = $state<{ error: EngineError; path: string | null } | null>(null);
  let seeded = false;

  $effect(() => {
    if (embedded) {
      // The dialog's draft is the loaded state, remembered once.
      if (!seeded) {
        seeded = true;
        loadedKeys = new Set(value.map(keyOf));
      }
      return;
    }
    void game.id;
    void api.getGame(game.id).then((found) => {
      const stored = structuredClone(found?.savePaths ?? []);
      loadedKeys = new Set(stored.map(keyOf));
      value = stored;
    });
  });

  /** The local hint for a row (core's own refusal replaces it on the first such row). */
  let coreRow = $derived(refused ? refusalRow(value, refused.path) : -1);
  let problems = $derived(
    value.map((rule, index) => {
      const found = rule.path.trim() === '' ? null : ruleProblem(rule);
      if (!found || (!refused && loadedKeys.has(keyOf(rule)))) return null;
      if (refused && index === coreRow && found.code === 'rules.tooWide') {
        return { text: `${refused.error.message} (${refused.error.code})`, core: true };
      }
      return { text: `${found.message} (${found.code})`, core: false };
    }),
  );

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
    refused = null;
    saved = false;
    try {
      await api.setGameSavePaths(game.id, $state.snapshot(value));
      saved = true;
      loadedKeys = new Set(value.map(keyOf));
    } catch (caught) {
      error = toEngineError(caught);
      if (error.code === 'rules.tooWide') refused = { error, path: firstWidePath(value) };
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
      <SaveRuleRow bind:rule={value[index]} {index} problem={problems[index]} onremove={() => value.splice(index, 1)} />
    {:else}
      <li class="muted">No rules. Saves are not backed up for this game.</li>
    {/each}
  </ul>
  <!-- Core's refusal shows once: on the row it belongs to, else here (a rule the local hint
       did not flag, when the two disagree). Once that row's path changed it shows nowhere. -->
  {#if error && !problems.some((problem) => problem?.core) && !(refused && refused.path !== null)}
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
