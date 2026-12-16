<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import ScrollText from 'lucide-svelte/icons/scroll-text';
  import { onDestroy } from 'svelte';
  import { api, toEngineError } from '../../api';
  import { friendly } from '../../play-errors';
  import type { LaunchAction } from '../../edit-types';
  import type { GameView } from '../../game';
  import { DraftBaseline, useDrafts } from '../../tab-drafts.svelte';
  import { withActionDefaults } from '../../tab-drafts-logic';
  import type { EngineError } from '../../types';
  import EmptyState from '../patterns/EmptyState.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import ActionRow from './ActionRow.svelte';

  type Props = { game: GameView; value?: LaunchAction[]; embedded?: boolean };

  // Embedded, the list is the dialog's draft and the dialog saves it. On the tab it is a
  // draft of its own: the tab's SaveBar saves or discards it.
  let { game, value = $bindable([]), embedded = false }: Props = $props();

  const drafts = useDrafts();
  let turn = 0;
  const draft = new DraftBaseline<LaunchAction[]>('actions');

  let error = $state<EngineError | null>(null);
  let busy = $state(false);
  let running = $derived(game.state === 'Running' || game.state === 'Suspended');
  let dirty = $derived(!embedded && draft.isDirty(value));

  // Read again whenever the game changes underneath (a refresh, a save elsewhere); edits in
  // progress stay.
  $effect(() => {
    if (embedded) return;
    void game.actions.join('\n');
    const id = game.id;
    const mine = ++turn;
    void api.getGame(id).then((found) => {
      if (mine !== turn || id !== game.id) return; // a late answer for an earlier game
      value = draft.read(id, withActionDefaults(structuredClone(found?.actions ?? [])), value);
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
      },
    }),
  );

  onDestroy(() => {
    turn++;
    if (!embedded) draft.leave(value);
  });

  function add(): void {
    value.push({
      name: '', executable: '', arguments: [], workingDir: null, isPrimary: value.length === 0,
      os: [], arch: null, kind: 'game',
    });
  }

  function makePrimary(index: number): void {
    value.forEach((action, at) => (action.isPrimary = at === index));
  }

  function remove(index: number): void {
    const [gone] = value.splice(index, 1);
    if (gone?.isPrimary && value[0]) value[0].isPrimary = true;
  }

  async function save(): Promise<boolean> {
    if (running || draft.gameId !== game.id) return false;
    busy = true;
    error = null;
    try {
      await api.setGameActions(game.id, $state.snapshot(value));
      draft.saved(value);
      return true;
    } catch (caught) {
      error = toEngineError(caught);
      return false;
    } finally {
      busy = false;
    }
  }
</script>

{#snippet body()}
  <div class={['block', !embedded && 'in-section']}>
    <SettingsRow
      icon={ScrollText}
      title="Launch actions"
      description="What runs when you press Play, and any extra tools. The primary one starts the game."
      divided={false}
    >
      {#snippet control()}
        <Button size="sm" icon={Plus} disabled={running || busy} onclick={add}>Add action</Button>
      {/snippet}
    </SettingsRow>
    <ul>
      {#each value as _, index (index)}
        <ActionRow
          bind:action={value[index]}
          {index}
          onremove={() => remove(index)}
          onprimary={() => makePrimary(index)}
        />
      {:else}
        <EmptyState as="li" text="No launch actions yet. Add one to make the game playable." />
      {/each}
    </ul>
    {#if error}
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
