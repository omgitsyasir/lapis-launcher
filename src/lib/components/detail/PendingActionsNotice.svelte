<script lang="ts">
  import type { GameView } from '../../game';
  import { noticeText } from '../../pending-actions-logic';
  import { pendingActions } from '../../stores/pending-actions.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import PendingActionsReview from './PendingActionsReview.svelte';

  let { game }: { game: GameView } = $props();

  let items = $derived(pendingActions.of(game.id));

  $effect(() => {
    void pendingActions.read(game.id);
  });
</script>

{#if items.length}
  <div class="line">
    <Notice tone="warn" boxed>{noticeText(items)} are waiting for you.</Notice>
    <Button size="sm" onclick={() => pendingActions.open(game.id)}>Review</Button>
  </div>
{/if}
<PendingActionsReview {game} />

<style>
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    margin-top: var(--space-2);
  }
</style>
