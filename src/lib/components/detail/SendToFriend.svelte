<script lang="ts">
  import Send from 'lucide-svelte/icons/send';
  import type { GameView } from '../../game';
  import { friendSend } from '../../stores/friend-send.svelte';
  import { friends } from '../../stores/friends.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import { p2pOffers } from '../../stores/p2p-offers.svelte';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import SendGameDialog from '../friends/SendGameDialog.svelte';
  import Button from '../ui/Button.svelte';
  import SendDialog from '../views/SendDialog.svelte';

  let { game }: { game: GameView } = $props();

  let dialog = $state<ReturnType<typeof SendDialog>>();

  let running = $derived(game.state === 'Running' || game.state === 'Suspended');
  let checking = $derived(p2pOffers.isPending(`send:${game.id}`));
  // With an identity and at least one friend the friend picker opens; otherwise the paired devices do.
  let toFriends = $derived(userIdentity.state?.state === 'ready' && friends.groups.friends.length > 0);
  // An identity on a core without friends calls: no send button until they exist.
  let later = $derived(userIdentity.state?.state === 'ready' && friends.availability === 'later');

  function open(): void {
    if (toFriends) friendSend.open({ gameId: game.id });
    else dialog?.show();
  }
</script>

{#if game.canShareP2P && p2p.running && !later}
  <Button icon={Send} disabled={running || checking} onclick={open}>
    {checking ? 'Checking files…' : 'Send to friend'}
  </Button>
  {#if running}
    <span class="muted">Close the game to send it.</span>
  {/if}
  <SendDialog bind:this={dialog} target={{ kind: 'game', id: game.id, title: game.title }} />
  <SendGameDialog mode="game" />
{/if}
