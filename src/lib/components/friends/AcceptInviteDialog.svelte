<script lang="ts">
  import { friendErrorText } from '../../friend-errors';
  import { friendInvites } from '../../stores/friend-invites.svelte';
  import { sync } from '../../stores/sync.svelte';
  import type { EngineError } from '../../types';
  import Dialog from '../patterns/Dialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  let dialog = $state<ReturnType<typeof Dialog>>();
  let text = $state('');
  let error = $state<EngineError | null>(null);

  export function show(): void {
    text = '';
    error = null;
    dialog?.show();
  }

  async function add(): Promise<void> {
    error = null;
    error = await friendInvites.accept(text);
    if (!error) dialog?.close();
  }
</script>

<Dialog
  bind:this={dialog}
  size="md"
  title="Add with a code"
  lede="Paste the link or code a friend sent you."
>
  <form
    id="accept-invite"
    onsubmit={(event) => {
      event.preventDefault();
      void add();
    }}
  >
    <label>
      Paste a link or code
      <textarea class="mono" rows="3" bind:value={text} spellcheck="false" autocomplete="off"></textarea>
    </label>
  </form>
  {#if error}
    <Notice tone="error">{friendErrorText(error)}</Notice>
    {#if error.code === 'friends.noTransport'}
      <div>
        <Button
          size="sm"
          onclick={() => {
            dialog?.close();
            sync.openExtensions();
          }}
        >
          Open Extensions
        </Button>
      </div>
    {/if}
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button
      variant="primary"
      type="submit"
      form="accept-invite"
      disabled={text.trim() === '' || friendInvites.busy}
    >
      Add
    </Button>
  {/snippet}
</Dialog>

<style>
  label {
    display: grid;
    gap: var(--space-1);
    font-weight: 600;
  }

  textarea {
    padding: 0.5rem 0.625rem;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
    color: inherit;
    font-weight: 400;
    resize: vertical;
  }
</style>
