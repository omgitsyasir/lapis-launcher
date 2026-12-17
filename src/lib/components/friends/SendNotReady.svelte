<script lang="ts">
  import { settingsTarget, type NoPathReason, type Verdict } from '../../friend-send';
  import { connection } from '../../stores/connection.svelte';
  import { friendSend } from '../../stores/friend-send.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  /** Why a friend cannot be sent to now. `name` is the cleaned label of the friend. */
  let { name, verdict, reason }: { name: string; verdict: Verdict; reason: NoPathReason | null } = $props();

  const SETTINGS = {
    p2p: { label: 'Open Settings > P2P', open: () => p2p.openSettings() },
    connection: { label: 'Open Settings > Connection', open: () => connection.openSettings() },
  } as const;

  const text = $derived.by(() => {
    if (verdict === 'p2p-off') return 'Peer-to-peer is off on this PC, so nothing can be sent.';
    if (verdict === 'offline') {
      return `None of ${name}'s devices is connected right now. Nothing is queued; try again once one of them connects.`;
    }
    if (reason === 'not-connected') {
      return `A direct connection to ${name}'s devices could not be made. A router, firewall or VPN on either side is the usual cause.`;
    }
    return `Lapis has no peer-to-peer address for ${name}'s devices yet, so there is nothing to send to.`;
  });
  const target = $derived(settingsTarget({ verdict, reason }));
  const link = $derived(target ? SETTINGS[target] : null);

  const openSettings = (open: () => void): void => {
    friendSend.close();
    open();
  };
</script>

<div class="block">
  <Notice tone={link ? 'warn' : 'info'}>{text}</Notice>
  {#if link}
    <Button size="sm" onclick={() => openSettings(link.open)}>{link.label}</Button>
  {/if}
</div>

<style>
  .block {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
  }
</style>
