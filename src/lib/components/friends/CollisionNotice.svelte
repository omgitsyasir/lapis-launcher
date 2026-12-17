<script lang="ts">
  import { randomAccountId } from '../../store-id-change';
  import { accountIdFromSteamId64, steamId64FromAccountId } from '../../store-id';
  import { friends } from '../../stores/friends.svelte';
  import { identity } from '../../stores/identity.svelte';
  import { storeIdMigration } from '../../stores/store-id-migration.svelte';
  import { toasts } from '../../stores/toasts.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  /** One friend (the profile dialog, either side) or, without it, every friend whose notice is mine to act on. */
  let { userId }: { userId?: string } = $props();

  const mine = $derived(
    friends.collisions.filter(
      (item) =>
        item.namespace === 'steam' && (userId === undefined ? item.shouldChange : item.friendUserId === userId),
    ),
  );
  let busy = $state(false);

  /** The label, with the fingerprint when another friend shares it (the list's own rule). */
  function nameOf(userId: string): string {
    const row = friends.rows.find((item) => item.userId === userId);
    if (!row) return 'A friend';
    return row.showFingerprint ? `${row.label} · ${row.fingerprint}` : row.label;
  }

  async function change(): Promise<void> {
    busy = true;
    try {
      const avoid = new Set(friends.steamAccountIds);
      if (identity.value) avoid.add(String(accountIdFromSteamId64(identity.value.steamId64)));
      const result = await storeIdMigration.change(steamId64FromAccountId(randomAccountId(avoid)));
      if (result.kind === 'invalid') toasts.push(result.message ?? 'That ID is not valid.', 'error');
      if (result.kind === 'applied') await identity.load();
    } finally {
      busy = false;
    }
  }
</script>

{#each mine as item (item.friendUserId)}
  <div class="row">
    <Notice tone="warn" boxed>
      {#if userId === undefined}
        {nameOf(item.friendUserId)} uses the same Steam ID as you. You joined later, so yours has to change.
      {:else if item.shouldChange}
        You use the same Steam ID. You joined later, so yours will be changed.
      {:else}
        You use the same Steam ID. They joined later, so they will be asked to change theirs.
      {/if}
    </Notice>
    {#if item.shouldChange}
      <Button size="sm" disabled={busy} onclick={change}>Change my Steam ID</Button>
    {/if}
  </div>
{/each}

<style>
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
