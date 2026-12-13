<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { api, toEngineError } from '../../api';
  import type { LaunchAction } from '../../edit-types';
  import type { GameView } from '../../game';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import ActionRow from './ActionRow.svelte';

  let { game }: { game: GameView } = $props();

  let actions = $state<LaunchAction[]>([]);
  let error = $state<EngineError | null>(null);
  let saved = $state(false);
  let busy = $state(false);
  let blocked = $derived(game.state === 'Running' || game.state === 'Suspended' || busy);

  // Read again whenever the game changes underneath (a refresh, a save elsewhere).
  $effect(() => {
    void game.actions.join('\n');
    void api.getGame(game.id).then((found) => {
      actions = structuredClone(found?.actions ?? []);
    });
  });

  function add(): void {
    saved = false;
    actions.push({
      name: '', executable: '', arguments: [], workingDir: null, isPrimary: actions.length === 0,
      os: [], arch: null, kind: 'game',
    });
  }

  function makePrimary(index: number): void {
    actions.forEach((action, at) => (action.isPrimary = at === index));
  }

  function remove(index: number): void {
    const [gone] = actions.splice(index, 1);
    if (gone?.isPrimary && actions[0]) actions[0].isPrimary = true;
  }

  async function save(): Promise<void> {
    busy = true;
    error = null;
    saved = false;
    try {
      await api.setGameActions(game.id, $state.snapshot(actions));
      saved = true;
    } catch (caught) {
      error = toEngineError(caught);
    }
    busy = false;
  }
</script>

<Card>
  <div class="head">
    <h2>Launch actions</h2>
    <Button size="sm" icon={Plus} disabled={blocked} onclick={add}>Add action</Button>
  </div>
  <ul>
    {#each actions as _, index (index)}
      <ActionRow
        bind:action={actions[index]}
        {index}
        onremove={() => remove(index)}
        onprimary={() => makePrimary(index)}
      />
    {:else}
      <li class="muted">No launch actions yet. Add one to make the game playable.</li>
    {/each}
  </ul>
  {#if error}
    <p class="error" role="alert">{error.message} ({error.code})</p>
  {/if}
  <div class="foot">
    {#if saved}<span class="muted" role="status">Saved.</span>{/if}
    <Button variant="primary" size="sm" disabled={blocked} onclick={save}>Save actions</Button>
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
