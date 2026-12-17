<script lang="ts">
  import { relativeTime } from '../../cloud-status';
  import { friendErrorText } from '../../friend-errors';
  import type { FriendRow } from '../../friend-rows';
  import { copyText } from '../../p2p-status';
  import { friendActions } from '../../stores/friend-actions.svelte';
  import { friendView } from '../../stores/friend-view.svelte';
  import { friends } from '../../stores/friends.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import NicknameForm from './NicknameForm.svelte';

  let { row }: { row: FriendRow } = $props();
  let confirming = $state<'remove' | 'block' | null>(null);
  let copied = $state(false);

  const busy = $derived(
    ['accept', 'remove', 'block', 'unblock'].some((action) => friendActions.pending[`${action}:${row.userId}`]),
  );
  const error = $derived(
    ['accept', 'remove', 'block', 'unblock'].map((a) => friendActions.errors[`${a}:${row.userId}`]).find(Boolean) ?? null,
  );
  const updated = $derived(
    row.updatedAtMs === null ? null : `Updated ${relativeTime(new Date(row.updatedAtMs).toISOString(), friends.now)}`,
  );

  function copyId(): void {
    copyText(row.userId);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  async function blockIt(): Promise<void> {
    const failed = await friendActions.block(row.userId);
    if (!failed) friendView.close();
  }
</script>

<div class="facts">
  <p class="status">{row.statusText || 'No status shared.'}</p>
  <p class="hint">
    {#if updated}{updated}.{:else}Nothing else has been shared yet.{/if}
    {#if row.viaRelay} Passed on by a mutual friend, so it can be out of date.{/if}
  </p>
  <div>
    <p class="title">User ID</p>
    <p class="id">
      <span class="mono">{row.userId}</span>
      <Button size="sm" onclick={copyId}>{copied ? 'Copied' : 'Copy'}</Button>
    </p>
    <p class="hint">Compare this with the id they send you if you are unsure it is them.</p>
  </div>
  {#if row.deviceTypes.length > 0}
    <p>Online on: {row.deviceTypes.join(', ')}</p>
  {/if}
  {#if row.state === 'friend'}
    <NicknameForm {row} />
  {/if}

  {#if error}<Notice tone="error">{friendErrorText(error)}</Notice>{/if}

  <div class="actions">
    {#if confirming === 'remove'}
      <p class="hint">
        They are told, and their profile and stats are deleted here. You must exchange a new invite to be friends again.
      </p>
      <Button size="sm" variant="primary" disabled={busy} onclick={() => friendActions.remove(row.userId)}>
        Confirm remove
      </Button>
      <Button size="sm" onclick={() => (confirming = null)}>Keep friend</Button>
    {:else if confirming === 'block'}
      <p class="hint">They can send you nothing while they are blocked.</p>
      <Button size="sm" variant="primary" disabled={busy} onclick={blockIt}>Confirm block</Button>
      <Button size="sm" onclick={() => (confirming = null)}>Cancel</Button>
    {:else if row.state === 'friend'}
      <Button size="sm" onclick={() => (confirming = 'remove')}>Remove friend</Button>
      <Button size="sm" onclick={() => (confirming = 'block')}>Block</Button>
    {:else if row.state === 'incoming'}
      <Button size="sm" variant="primary" disabled={busy} onclick={() => friendActions.accept(row.userId)}>Accept</Button>
      <Button size="sm" disabled={busy} onclick={() => friendActions.remove(row.userId)}>Decline</Button>
      <Button size="sm" onclick={() => (confirming = 'block')}>Block</Button>
    {:else if row.state === 'outgoing'}
      <Button size="sm" disabled={busy} onclick={() => friendActions.remove(row.userId)}>Cancel request</Button>
    {:else}
      <Button size="sm" disabled={busy} onclick={() => friendActions.unblock(row.userId)}>Unblock</Button>
    {/if}
  </div>
</div>

<style>
  .facts {
    display: grid;
    gap: var(--space-3);
  }

  p {
    margin: 0;
  }

  .status {
    overflow-wrap: anywhere;
  }

  .title {
    font-weight: 600;
  }

  .id {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .id .mono {
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .actions p {
    flex-basis: 100%;
  }
</style>
