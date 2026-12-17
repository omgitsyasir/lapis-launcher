<script lang="ts">
  import { friends } from '../../stores/friends.svelte';
  import { JOIN_NOTICE_TEXT, joinApproval } from '../../stores/join-approval.svelte';
  import { MIGRATION_NOTICE_TEXT, storeIdMigration } from '../../stores/store-id-migration.svelte';
  import CollisionNotice from '../friends/CollisionNotice.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  const waiting = $derived(joinApproval.open);
  const colliding = $derived(friends.collisions.some((item) => item.namespace === 'steam' && item.shouldChange));
  const moving = $derived(storeIdMigration.pending !== null && !storeIdMigration.dialogOpen);

  // A request that runs out leaves the notice even while no dialog is open.
  $effect(() => {
    if (joinApproval.requests.length === 0) return;
    const timer = setInterval(() => joinApproval.tick(), 1000);
    return () => clearInterval(timer);
  });
</script>

{#if waiting.length > 0 || moving || colliding}
  <div class="notices">
    {#each waiting as request (request.requestId)}
      <div class="row">
        <Notice tone="info" boxed>{JOIN_NOTICE_TEXT}: {request.name} ({request.os}).</Notice>
        <Button size="sm" onclick={() => joinApproval.review(request.requestId)}>Review</Button>
      </div>
    {/each}
    <CollisionNotice />
    {#if moving}
      <div class="row">
        <Notice tone="warn" boxed>{MIGRATION_NOTICE_TEXT}.</Notice>
        <Button size="sm" onclick={() => storeIdMigration.open()}>Review</Button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .notices {
    display: grid;
    gap: var(--space-2);
    padding: var(--space-2) 1.25rem 0;
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .row :global(.notice) {
    flex: 1;
    margin: 0;
  }
</style>
