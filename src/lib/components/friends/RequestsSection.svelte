<script lang="ts">
  import { friendErrorText } from '../../friend-errors';
  import type { FriendRow } from '../../friend-rows';
  import { friendActions } from '../../stores/friend-actions.svelte';
  import { friendView } from '../../stores/friend-view.svelte';
  import { friends } from '../../stores/friends.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import FriendAvatar from './FriendAvatar.svelte';

  const incoming = $derived(friends.groups.incoming);
  const outgoing = $derived(friends.groups.outgoing);
  /** The outgoing request whose cancel waits for a second click. */
  let cancelling = $state<string | null>(null);
  /** The incoming request whose block waits for a second click. */
  let blocking = $state<string | null>(null);

  const busy = (userId: string): boolean =>
    ['accept', 'remove', 'block'].some((action) => friendActions.pending[`${action}:${userId}`]);
  const errorOf = (userId: string) =>
    ['accept', 'remove', 'block'].map((action) => friendActions.errors[`${action}:${userId}`]).find(Boolean) ?? null;
</script>

{#if incoming.length > 0 || outgoing.length > 0}
  <section aria-labelledby="requests-title">
    <h3 id="requests-title">Requests ({incoming.length + outgoing.length})</h3>
    <ul>
      {#each incoming as row (row.userId)}
        {@render person(row)}
        <li class="actions">
          {#if blocking === row.userId}
            <span class="hint">Block {row.label}? They can send you nothing while blocked.</span>
            <Button
              size="sm"
              variant="primary"
              disabled={busy(row.userId)}
              onclick={async () => {
                await friendActions.block(row.userId);
                blocking = null;
              }}
            >
              Confirm block
            </Button>
            <Button size="sm" onclick={() => (blocking = null)}>Cancel</Button>
          {:else}
            <Button size="sm" variant="primary" disabled={busy(row.userId)} onclick={() => friendActions.accept(row.userId)}>
              Accept
            </Button>
            <Button size="sm" disabled={busy(row.userId)} onclick={() => friendActions.remove(row.userId)}>Decline</Button>
            <Button size="sm" disabled={busy(row.userId)} onclick={() => (blocking = row.userId)}>Block</Button>
          {/if}
        </li>
        {@render problem(row.userId)}
      {/each}
      {#each outgoing as row (row.userId)}
        {@render person(row)}
        <li class="actions">
          {#if cancelling === row.userId}
            <span class="hint">Cancel the request{row.name === 'New friend' ? '' : ` to ${row.label}`}?</span>
            <Button
              size="sm"
              variant="primary"
              disabled={busy(row.userId)}
              onclick={async () => {
                await friendActions.remove(row.userId);
                cancelling = null;
              }}
            >
              Confirm
            </Button>
            <Button size="sm" onclick={() => (cancelling = null)}>Keep it</Button>
          {:else}
            <Button size="sm" disabled={busy(row.userId)} onclick={() => (cancelling = row.userId)}>
              Cancel request
            </Button>
          {/if}
        </li>
        {@render problem(row.userId)}
      {/each}
    </ul>
  </section>
{/if}

{#snippet person(row: FriendRow)}
  <li>
    <button type="button" class="person" onclick={() => friendView.open(row.userId)}>
      <FriendAvatar hash={row.avatarHash} name={row.label} accent={row.accent} />
      <span class="text">
        <span>
          <strong>{row.state === 'outgoing' && row.name === 'New friend' ? 'Waiting for a reply' : row.label}</strong>
          <span class="mono muted">· {row.fingerprint}</span>
        </span>
        {#if row.statusText}<span class="hint">{row.statusText}</span>{/if}
      </span>
    </button>
  </li>
{/snippet}

{#snippet problem(userId: string)}
  {@const error = errorOf(userId)}
  {#if error}<li><Notice tone="error">{friendErrorText(error)}</Notice></li>{/if}
{/snippet}

<style>
  section {
    margin-bottom: var(--space-4);
  }

  h3 {
    margin-bottom: var(--space-2);
  }

  ul {
    display: grid;
    gap: var(--space-1);
  }

  .person {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    padding: var(--space-2) var(--space-3) 0;
    border-top: 1px solid var(--border-subtle);
    text-align: left;
  }

  .text {
    display: grid;
    min-width: 0;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding-left: 4rem;
  }
</style>
