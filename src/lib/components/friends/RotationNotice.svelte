<script lang="ts">
  import { rotationErrorText } from '../../friend-errors';
  import type { FriendRow } from '../../friend-rows';
  import { friendActions } from '../../stores/friend-actions.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  let { row }: { row: FriendRow } = $props();
  const error = $derived(friendActions.errors[`rotation:${row.userId}`]);
</script>

{#if row.pendingRotation}
  {@const shown = row.pendingRotation.newUserId}
  <div class="rotation">
    <Notice tone="warn" boxed>
      The identity of {row.label} changed. Check with them another way that it is really them before you accept.
    </Notice>
    <div>
      <Button
        size="sm"
        disabled={friendActions.pending[`rotation:${row.userId}`]}
        onclick={() => friendActions.acceptRotation(row.userId, shown)}
      >
        Accept new identity
      </Button>
    </div>
    {#if error}
      <Notice tone="error">
        {rotationErrorText(row.label, friendActions.rotationSent[row.userId], shown, error)}
      </Notice>
    {/if}
  </div>
{/if}

<style>
  .rotation {
    display: grid;
    gap: var(--space-2);
  }
</style>
