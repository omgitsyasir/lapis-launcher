<script lang="ts">
  import { choices, choicesNote, sideViews, stepLabel } from '../../conflict-logic';
  import type { ConflictChoice } from '../../sync-types';
  import type { EngineError } from '../../types';
  import { conflicts } from '../../stores/conflicts.svelte';
  import { library } from '../../stores/library.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import Button from '../ui/Button.svelte';
  import ConflictSide from './ConflictSide.svelte';

  // One dialog for the whole window; `conflicts.dialogGame` says which game it is for.
  let dialog = $state<Dialog>();
  let resolved = $state(0);
  let busy = $state(false);
  let failure = $state<EngineError | null>(null);

  let gameId = $derived(conflicts.dialogGame);
  let queue = $derived(gameId ? conflicts.of(gameId) : []);
  let current = $derived(queue[0]);
  let game = $derived(gameId ? library.find(gameId) : undefined);
  let running = $derived(game?.state === 'Running' || game?.state === 'Suspended');
  // The engine refuses while the game runs; choosing is off until the game has closed.
  let blocked = $derived(busy || (failure?.code === 'game.running' && running));
  let views = $derived(current ? sideViews(current, Date.now()) : []);
  let step = $derived(stepLabel(resolved, resolved + queue.length));

  $effect(() => {
    if (!gameId) return;
    if (current) {
      dialog?.show();
    } else {
      dialog?.close();
      conflicts.dialogGame = null;
    }
  });

  async function choose(choice: ConflictChoice): Promise<void> {
    if (!current) return;
    busy = true;
    failure = await conflicts.resolve(current.id, choice);
    busy = false;
    if (!failure) resolved += 1;
  }

  function onclose(): void {
    conflicts.dialogGame = null;
    resolved = 0;
    failure = null;
  }
</script>

<Dialog
  bind:this={dialog}
  size="md"
  title={game ? `Your saves differ: ${game.title}` : 'Your saves differ'}
  lede={step ? `Conflict ${step}. Choose which saves to keep.` : 'Choose which saves to keep.'}
  {onclose}
>
  {#if current}
    <div class="sides">
      {#each views as view (view.side)}
        <ConflictSide {view} />
      {/each}
    </div>
    <p class="hint">{choicesNote(current)}</p>
    {#if failure}
      <ProblemRow message={failure.message} code={failure.code} />
    {/if}
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    {#if current}
      {#each choices(current) as option (option.choice)}
        <Button
          variant={option.choice === 'keepBoth' ? 'primary' : 'secondary'}
          disabled={blocked}
          onclick={() => void choose(option.choice)}
        >
          {option.label}
        </Button>
      {/each}
    {/if}
  {/snippet}
</Dialog>

<style>
  .sides {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(13rem, 1fr));
    gap: var(--space-3);
  }
</style>
