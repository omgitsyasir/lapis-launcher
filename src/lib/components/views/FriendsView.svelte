<script lang="ts">
  import Copy from 'lucide-svelte/icons/copy';
  import { onMount } from 'svelte';
  import { P2P_STATUS, copyText } from '../../p2p-status';
  import { p2p } from '../../stores/p2p.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import FriendList from './FriendList.svelte';
  import IncomingOffers from './IncomingOffers.svelte';
  import OutgoingOffers from './OutgoingOffers.svelte';
  import PairingCard from './PairingCard.svelte';
  import TrustPrompt from './TrustPrompt.svelte';

  onMount(() => void p2p.start().then(() => p2p.refreshStatus().catch(() => undefined)));

  let status = $derived(p2p.status);
  let shown = $derived(P2P_STATUS[status?.state ?? 'unavailable']);
</script>

<div class="head">
  <h1>Friends</h1>
</div>
{#if !p2p.running}
  <Card>
    <h2>Peer-to-peer is not running</h2>
    <p><Pill tone={shown.tone}>{shown.label}</Pill></p>
    {#if status?.detail}
      <p>{status.detail}</p>
    {/if}
    <p class="muted">Turn it on, and see what it needs, in Settings.</p>
    <Button variant="primary" onclick={() => p2p.openSettings()}>Open Settings &gt; P2P</Button>
  </Card>
{:else}
  <div class="stack">
    <Card>
      <h2>This device</h2>
      <p>{status?.deviceName ?? 'This PC'}</p>
      {#if status?.deviceId}
        <p class="id">
          <span class="mono muted">{status.deviceId}</span>
          <Button
            size="sm"
            variant="ghost"
            icon={Copy}
            aria-label="Copy device id"
            onclick={() => copyText(status?.deviceId ?? '')}
          />
        </p>
      {/if}
    </Card>
    <PairingCard />
    <FriendList />
    <IncomingOffers />
    <OutgoingOffers />
  </div>
{/if}
<TrustPrompt />

<style>
  .head {
    margin-bottom: 1rem;
  }

  .stack {
    display: grid;
    gap: 0.75rem;
  }

  p {
    margin: 0.375rem 0;
    overflow-wrap: anywhere;
  }

  .id {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
</style>
