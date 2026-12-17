<script lang="ts">
  import { friendErrorText } from '../../friend-errors';
  import type { FriendRow } from '../../friend-rows';
  import { MAX_NAME_CHARS } from '../../profile-types';
  import { friendActions } from '../../stores/friend-actions.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  let { row }: { row: FriendRow } = $props();
  let draft = $state('');
  let seeded = '';

  // Starts from the saved nickname, and again when it changes elsewhere.
  $effect(() => {
    const saved = row.nickname ?? '';
    if (saved !== seeded) {
      seeded = saved;
      draft = saved;
    }
  });

  const pending = $derived(friendActions.pending[`rename:${row.userId}`]);
  const error = $derived(friendActions.errors[`rename:${row.userId}`]);
  const same = $derived(draft.trim() === (row.nickname ?? ''));
</script>

<form
  onsubmit={(event) => {
    event.preventDefault();
    void friendActions.rename(row.userId, draft.trim() || null);
  }}
>
  <label for="nick-{row.userId}">Nickname</label>
  <div class="line">
    <input id="nick-{row.userId}" bind:value={draft} placeholder={row.name} aria-describedby="nick-hint-{row.userId}" />
    <Button size="sm" variant="primary" type="submit" disabled={pending || same || [...draft].length > MAX_NAME_CHARS}>
      Save
    </Button>
    <Button
      size="sm"
      disabled={pending || !row.nickname}
      onclick={() => {
        draft = '';
        void friendActions.rename(row.userId, null);
      }}
    >
      Clear
    </Button>
  </div>
  <p class="hint" id="nick-hint-{row.userId}">Only you see this. Up to {MAX_NAME_CHARS} characters.</p>
  {#if error}<Notice tone="error">{friendErrorText(error)}</Notice>{/if}
</form>

<style>
  form {
    display: grid;
    gap: var(--space-1);
  }

  label {
    font-weight: 600;
  }

  .line {
    display: flex;
    gap: var(--space-2);
  }

  input {
    flex: 1;
    min-width: 0;
  }
</style>
