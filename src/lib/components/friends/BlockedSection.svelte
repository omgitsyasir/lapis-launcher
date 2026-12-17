<script lang="ts">
  import { friendErrorText } from '../../friend-errors';
  import { friendActions } from '../../stores/friend-actions.svelte';
  import { friends } from '../../stores/friends.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  const blocked = $derived(friends.groups.blocked);
</script>

{#if blocked.length > 0}
  <details>
    <summary>Blocked ({blocked.length})</summary>
    <p class="hint">People you block can send you nothing while they are blocked.</p>
    <ul>
      {#each blocked as row (row.userId)}
        <li>
          <span>
            {row.label}
            <span class="mono muted">· {row.fingerprint}</span>
          </span>
          <Button
            size="sm"
            disabled={friendActions.pending[`unblock:${row.userId}`]}
            onclick={() => friendActions.unblock(row.userId)}
          >
            Unblock
          </Button>
        </li>
        {@const error = friendActions.errors[`unblock:${row.userId}`]}
        {#if error}<li><Notice tone="error">{friendErrorText(error)}</Notice></li>{/if}
      {/each}
    </ul>
  </details>
{/if}

<style>
  details {
    margin-top: var(--space-4);
  }

  summary {
    cursor: pointer;
    font-weight: 600;
  }

  ul {
    display: grid;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }
</style>
