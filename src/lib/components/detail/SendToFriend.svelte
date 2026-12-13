<script lang="ts">
  import Send from 'lucide-svelte/icons/send';
  import type { GameView } from '../../game';
  import { p2p } from '../../stores/p2p.svelte';
  import { p2pOffers } from '../../stores/p2p-offers.svelte';
  import Button from '../ui/Button.svelte';
  import SendDialog from '../views/SendDialog.svelte';

  let { game }: { game: GameView } = $props();

  let dialog = $state<ReturnType<typeof SendDialog>>();

  let running = $derived(game.state === 'Running' || game.state === 'Suspended');
  let checking = $derived(p2pOffers.isPending(`send:${game.id}`));
</script>

{#if game.canShareP2P && p2p.running}
  <Button icon={Send} disabled={running || checking} onclick={() => dialog?.show()}>
    {checking ? 'Checking files…' : 'Send to friend'}
  </Button>
  {#if running}
    <span class="muted">Close the game to send it.</span>
  {/if}
  <SendDialog bind:this={dialog} target={{ kind: 'game', id: game.id, title: game.title }} />
{/if}
