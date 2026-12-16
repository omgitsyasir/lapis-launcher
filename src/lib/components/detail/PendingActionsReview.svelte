<script lang="ts">
  import type { GameView } from '../../game';
  import { NOTHING_RUNS, fromName, reasonLabel, summarize } from '../../pending-actions-logic';
  import { pendingActions } from '../../stores/pending-actions.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';

  let { game }: { game: GameView } = $props();

  let dialog = $state<Dialog>();
  let items = $derived(pendingActions.of(game.id));
  let error = $derived(pendingActions.errors.get(game.id));
  let wanted = $derived(pendingActions.dialogGame === game.id);

  $effect(() => {
    if (wanted) dialog?.show();
    else dialog?.close();
  });
</script>

<Dialog
  bind:this={dialog}
  title="Launch options from other devices"
  lede={NOTHING_RUNS}
  onclose={() => wanted && pendingActions.close()}
>
  <ul>
    {#each items as item (item.actionId)}
      <li class="item">
        <div class="text">
          <p>
            <b>{item.action.name}</b>
            <Pill tone={item.reason === 'new' ? 'accent' : 'warn'}>{reasonLabel(item.reason)}</Pill>
          </p>
          <p class="mono hint">{summarize(item.action)}</p>
          <p class="hint">From {fromName(item)}</p>
        </div>
        <Button
          size="sm"
          variant="primary"
          disabled={pendingActions.busy}
          onclick={() => void pendingActions.accept(game.id, [item.actionId])}
        >
          Accept
        </Button>
        <Button
          size="sm"
          disabled={pendingActions.busy}
          onclick={() => void pendingActions.reject(game.id, [item.actionId])}
        >
          Reject
        </Button>
      </li>
    {:else}
      <li class="muted">Nothing is waiting for your decision.</li>
    {/each}
  </ul>
  <p class="hint">Rejecting hides an option on this device only.</p>
  {#if error}
    <Notice tone="error" {error} />
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => pendingActions.close()}>Close</Button>
    {#if items.length > 1}
      <Button
        variant="primary"
        disabled={pendingActions.busy}
        onclick={() => void pendingActions.acceptAll(game.id)}
      >
        Accept all
      </Button>
    {/if}
  {/snippet}
</Dialog>

<style>
  ul {
    display: grid;
    gap: var(--space-2);
  }

  .item {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
  }

  .text {
    flex: 1 1 12rem;
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
