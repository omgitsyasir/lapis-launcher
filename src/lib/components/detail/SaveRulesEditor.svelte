<script lang="ts">
  import FolderSearch from 'lucide-svelte/icons/folder-search';
  import Plus from 'lucide-svelte/icons/plus';
  import { onDestroy } from 'svelte';
  import { api, toEngineError } from '../../api';
  import { friendly } from '../../play-errors';
  import type { SavePathRule } from '../../edit-types';
  import type { GameView } from '../../game';
  import { DraftBaseline, useDrafts } from '../../tab-drafts.svelte';
  import type { EngineError } from '../../types';
  import { TOKEN_HELP } from '../../path-help';
  import { firstWidePath, refusalRow, ruleProblem } from '../../save-rule-logic';
  import EmptyState from '../patterns/EmptyState.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import SaveRuleRow from './SaveRuleRow.svelte';

  type Props = { game: GameView; value?: SavePathRule[]; embedded?: boolean };

  // Embedded, the list is the dialog's draft and the dialog saves it. On the tab it is a
  // draft of its own: the tab's SaveBar saves or discards it.
  let { game, value = $bindable([]), embedded = false }: Props = $props();

  const drafts = useDrafts();
  let turn = 0;
  const draft = new DraftBaseline<SavePathRule[]>('rules');

  let error = $state<EngineError | null>(null);
  let busy = $state(false);
  let running = $derived(game.state === 'Running' || game.state === 'Suspended');
  let dirty = $derived(!embedded && draft.isDirty(value));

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
    const id = game.id;
    const mine = ++turn;
    void api.getGame(id).then((found) => {
      if (mine !== turn || id !== game.id) return; // a late answer for an earlier game
      const stored = structuredClone(found?.savePaths ?? []);
      loadedKeys = new Set(stored.map(keyOf));
      value = draft.read(id, stored, value);
    });
  });

  $effect(() =>
    (embedded ? undefined : drafts)?.register({
      get gameId() { return draft.gameId; },
      get dirty() { return dirty; },
      get blocked() { return running; },
      save,
      discard() {
        value = draft.stored();
        error = null;
        refused = null;
      },
    }),
  );

  onDestroy(() => {
    turn++;
    if (!embedded) draft.leave(value);
  });

  /** The local hint for a row (core's own refusal replaces it on the first such row). */
  let coreRow = $derived(refused ? refusalRow(value, refused.path) : -1);
  let problems = $derived(
    value.map((rule, index) => {
      const found = rule.path.trim() === '' ? null : ruleProblem(rule);
      if (!found || (!refused && loadedKeys.has(keyOf(rule)))) return null;
      if (refused && index === coreRow && found.code === 'rules.tooWide') {
        return { message: friendly(refused.error), code: refused.error.code, core: true };
      }
      return { message: found.message, code: found.code, core: false };
    }),
  );

  function add(): void {
    value.push({
      path: '', kind: 'File', os: [], workingDir: null, isRegex: false, include: [],
      recursive: false, store: null,
    });
  }

  async function save(): Promise<boolean> {
    if (running || draft.gameId !== game.id) return false;
    busy = true;
    error = null;
    refused = null;
    try {
      await api.setGameSavePaths(game.id, $state.snapshot(value));
      loadedKeys = new Set(value.map(keyOf));
      draft.saved(value);
      return true;
    } catch (caught) {
      error = toEngineError(caught);
      if (error.code === 'rules.tooWide') refused = { error, path: firstWidePath(value) };
      return false;
    } finally {
      busy = false;
    }
  }
</script>

{#snippet body()}
  <div class={['block', !embedded && 'in-section']}>
    <SettingsRow
      icon={FolderSearch}
      title="Save locations"
      description={TOKEN_HELP}
      divided={false}
    >
      {#snippet control()}
        <Button size="sm" icon={Plus} disabled={running || busy} onclick={add}>Add rule</Button>
      {/snippet}
    </SettingsRow>
    <ul>
      {#each value as _, index (index)}
        <SaveRuleRow bind:rule={value[index]} {index} problem={problems[index]} onremove={() => value.splice(index, 1)} />
      {:else}
        <EmptyState as="li" text="No save rules. Lapis takes no snapshots of this game's saves." />
      {/each}
    </ul>
    <!-- Core's refusal shows once: on the row it belongs to, else here (a rule the local hint
         did not flag, when the two disagree). Once that row's path changed it shows nowhere. -->
    {#if error && !problems.some((problem) => problem?.core) && !(refused && refused.path !== null)}
      <div class="problem">
        <ProblemRow message={friendly(error)} code={error.code} detail={error.message} />
      </div>
    {/if}
  </div>
{/snippet}

{#if embedded}
  <Card>{@render body()}</Card>
{:else}
  {@render body()}
{/if}

<style>
  .in-section {
    --row-pad: var(--space-4);
  }

  .in-section:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }

  ul > :global(.muted) {
    padding: 0 var(--row-pad, 0) var(--space-3);
  }

  .problem {
    padding: var(--space-2) var(--row-pad, 0) var(--space-3);
  }
</style>
