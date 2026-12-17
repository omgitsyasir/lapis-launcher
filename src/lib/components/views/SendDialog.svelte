<script lang="ts">
  import { deviceLabel } from '../../device-label';
  import { p2pErrorText } from '../../p2p-errors';
  import { p2p } from '../../stores/p2p.svelte';
  import { p2pOffers } from '../../stores/p2p-offers.svelte';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Notice from '../patterns/Notice.svelte';

  type Target = { kind: 'game' | 'extension'; id: string; title: string };

  let { target }: { target: Target } = $props();

  let dialog = $state<HTMLDialogElement>();
  let chosen = $state<string[]>([]);
  let error = $state<EngineError | null>(null);
  let opener: HTMLElement | null = null;

  let busy = $derived(p2pOffers.isPending(`send:${target.id}`));

  export function show(): void {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    chosen = [];
    error = null;
    void p2p.refreshFriends();
    dialog?.showModal();
  }

  async function send(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    error =
      target.kind === 'game'
        ? await p2pOffers.offerGame(target.id, chosen)
        : await p2pOffers.offerExtension(target.id, chosen);
    if (!error) dialog?.close();
  }
</script>

<dialog bind:this={dialog} aria-label="Send to friend" onclose={() => opener?.focus()}>
  <form onsubmit={send}>
    <h2>Send {target.title}</h2>
    <p class="muted">
      Friends you pick can download it from you. You can withdraw it at any time.
    </p>
    {#if p2p.friends.length === 0}
      <p>You have no friends yet. Pair a device in Friends first.</p>
    {:else}
      <fieldset>
        <legend class="sr-only">Friends</legend>
        {#each p2p.friends as friend (friend.deviceId)}
          <label>
            <input type="checkbox" bind:group={chosen} value={friend.deviceId} />
            {deviceLabel(friend.name, friend.deviceId)}
          </label>
        {/each}
      </fieldset>
    {/if}
    {#if busy && target.kind === 'game'}
      <p class="muted" role="status">Checking files…</p>
    {/if}
    {#if error}
      <Notice tone="error">{p2pErrorText(error)}</Notice>
    {/if}
    <div class="actions">
      <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
      <Button variant="primary" type="submit" disabled={busy || chosen.length === 0}>Send</Button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(26rem, 100vw - 2rem);
    margin: auto;
    padding: var(--space-5);
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  form {
    display: grid;
    gap: var(--space-3);
  }

  fieldset {
    display: grid;
    gap: var(--space-2);
    border: 0;
  }

  label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  input[type='checkbox'] {
    accent-color: var(--accent);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
</style>
