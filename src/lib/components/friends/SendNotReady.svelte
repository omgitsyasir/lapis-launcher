<script lang="ts">
  import { settingsCanHelp, type NoPathReason, type Verdict } from '../../friend-send';
  import { friendSend } from '../../stores/friend-send.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  /** Why a friend cannot be sent to now. `name` is the cleaned label of the friend. */
  let { name, verdict, reason }: { name: string; verdict: Verdict; reason: NoPathReason | null } = $props();

  // The one place that links to the P2P settings. When Settings > Connection (P9-02) merges, the
  // label and the call below are the only lines that change.
  const SETTINGS_LABEL = 'Open Settings > P2P';
  const openSettings = (): void => {
    friendSend.close();
    p2p.openSettings();
  };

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
  const helps = $derived(settingsCanHelp({ verdict, reason }));
</script>

<div class="block">
  <Notice tone={helps ? 'warn' : 'info'}>{text}</Notice>
  {#if helps}
    <Button size="sm" onclick={openSettings}>{SETTINGS_LABEL}</Button>
  {/if}
</div>

<style>
  .block {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
  }
</style>
