<script lang="ts">
  import Copy from 'lucide-svelte/icons/copy';
  import { copyText, p2pStatusPill } from '../../p2p-status';
  import { p2p } from '../../stores/p2p.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import FriendList from './FriendList.svelte';
  import FriendsDevicesNote from './FriendsDevicesNote.svelte';
  import IncomingOffers from './IncomingOffers.svelte';
  import OutgoingOffers from './OutgoingOffers.svelte';
  import PairingCard from './PairingCard.svelte';

  /** Under the Friends page: the pairing parts fold away, offers stay in sight. */
  let { compact = false }: { compact?: boolean } = $props();

  let status = $derived(p2p.status);
  let shown = $derived(p2pStatusPill(status));
</script>

{#snippet notRunning()}
  <Card>
    <h2>Peer-to-peer is not running</h2>
    <p><Pill tone={shown.tone}>{shown.label}</Pill></p>
    {#if status?.detail}
      <p>{status.detail}</p>
    {/if}
    <p class="muted">Turn it on, and see what it needs, in Settings.</p>
    <Button variant="primary" onclick={() => p2p.openSettings()}>Open Settings › P2P</Button>
  </Card>
{/snippet}

{#snippet pairing()}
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
  <FriendsDevicesNote />
  <PairingCard />
  <FriendList title={compact ? 'Paired devices' : 'Friends'} />
{/snippet}

{#if !p2p.running}
  {#if compact}
    <details>
      <summary>Peer-to-peer game sharing and paired devices</summary>
      {@render notRunning()}
    </details>
  {:else}
    {@render notRunning()}
  {/if}
{:else if compact}
  <div class="stack">
    <details>
      <summary>Peer-to-peer game sharing and paired devices</summary>
      <div class="stack inner">{@render pairing()}</div>
    </details>
    <IncomingOffers />
    <OutgoingOffers />
  </div>
{:else}
  <div class="stack">
    {@render pairing()}
    <IncomingOffers />
    <OutgoingOffers />
  </div>
{/if}

<style>
  .stack {
    display: grid;
    gap: 0.75rem;
  }

  .inner {
    margin-top: var(--space-3);
  }

  summary {
    cursor: pointer;
    font-weight: 600;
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
