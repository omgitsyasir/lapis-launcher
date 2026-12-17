<script lang="ts">
  import { tick } from 'svelte';
  import { cleanText } from '../../friend-rows';
  import { VERDICT_CHIP } from '../../friend-send';
  import { p2pErrorText } from '../../p2p-errors';
  import { friendSend } from '../../stores/friend-send.svelte';
  import { library } from '../../stores/library.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import SendDialog from '../views/SendDialog.svelte';
  import FriendAvatar from './FriendAvatar.svelte';
  import SendDevicePicker from './SendDevicePicker.svelte';
  import SendFriendPicker from './SendFriendPicker.svelte';
  import SendGamePicker from './SendGamePicker.svelte';
  import SendNotReady from './SendNotReady.svelte';

  /** `friend`: opened from a friend's profile; `game`: opened from a game page. Each host mounts its own. */
  let { mode }: { mode: 'friend' | 'game' } = $props();

  let dialog = $state<ReturnType<typeof Dialog>>();
  let paired = $state<ReturnType<typeof SendDialog>>();
  /** The game handed to the older dialog; it outlives this dialog's own request. */
  let pairedGame = $state<{ id: string; title: string } | null>(null);

  const request = $derived(friendSend.request);
  const mine = $derived(
    request !== null && (mode === 'game' ? request.gameId !== undefined : request.friendId !== undefined),
  );
  const target = $derived(request?.friendId ? friendSend.planOf(request.friendId) : null);
  const gameId = $derived(friendSend.gameId);
  const title = $derived(
    mode === 'game'
      ? `Send ${cleanText(library.title(request?.gameId ?? null))}`
      : `Send a game to ${target?.row.label ?? 'a friend'}`,
  );
  const sendable = $derived(target?.plan.verdict === 'ready' || target?.plan.verdict === 'pick');

  // The dialog follows the store: open while a request of this kind is, closed when it goes.
  $effect(() => {
    if (mine) dialog?.show();
    else dialog?.close();
  });

  /** Peers that are paired in P2P but are not friends stay reachable through the older dialog. */
  async function usePairedDevice(): Promise<void> {
    if (!gameId) return;
    pairedGame = { id: gameId, title: cleanText(library.title(gameId)) };
    await tick();
    paired?.show();
    friendSend.close();
  }
</script>

<Dialog bind:this={dialog} size="md" {title} lede="They have to accept it before anything is sent." onclose={() => friendSend.close()}>
  {#if mine && request}
    {#if mode === 'game'}
      <SendFriendPicker />
    {:else if target}
      <div class="head">
        <FriendAvatar hash={target.row.avatarHash} name={target.row.label} accent={target.row.accent} />
        <div>
          <p class="name">{target.row.label}</p>
          <p class="hint">{target.row.lastSeenText}</p>
        </div>
        {#if !sendable}
          {@const chip = VERDICT_CHIP[target.plan.verdict]}
          <Pill tone={chip.tone}>{chip.label}</Pill>
        {/if}
      </div>
      {#if sendable}
        <SendGamePicker />
        <SendDevicePicker {target} />
      {:else}
        <SendNotReady name={target.row.label} verdict={target.plan.verdict} reason={target.plan.reason} />
      {/if}
    {/if}
    {#if friendSend.busy}
      <p class="muted" role="status">Checking files…</p>
    {/if}
    {#if friendSend.error}
      <Notice tone="error">{p2pErrorText(friendSend.error)}</Notice>
    {/if}
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => friendSend.close()}>Cancel</Button>
    {#if gameId}
      <Button onclick={() => void usePairedDevice()}>Send to a paired device instead</Button>
    {/if}
    {#if mode === 'game' || sendable}
      <Button variant="primary" disabled={!friendSend.canSend || friendSend.busy} onclick={() => void friendSend.send()}>
        Send
      </Button>
    {/if}
  {/snippet}
</Dialog>

{#if pairedGame}
  <SendDialog bind:this={paired} target={{ kind: 'game', ...pairedGame }} />
{/if}

<style>
  .head {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  p {
    margin: 0;
  }

  .name {
    font-weight: 600;
  }
</style>
