<script lang="ts">
  import { formatBytes, formatDate } from '../../format';
  import { deviceLabel } from '../../device-label';
  import { p2pErrorText } from '../../p2p-errors';
  import { friendSend } from '../../stores/friend-send.svelte';
  import { p2pOffers } from '../../stores/p2p-offers.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import Notice from '../patterns/Notice.svelte';

  /** The friend's label when our friends list holds this device, else what the daemon calls it. */
  const recipient = (friend: { deviceId: string; name: string | null }): string =>
    friendSend.senderOf(friend.deviceId)?.label ?? deviceLabel(friend.name, friend.deviceId);
  const sent = (friend: { bytesDone: number | null; bytesTotal: number | null }): boolean =>
    friend.bytesTotal !== null && friend.bytesDone === friend.bytesTotal;
  const percent = (friend: { bytesDone: number | null; bytesTotal: number | null }): number =>
    friend.bytesTotal ? Math.floor(((friend.bytesDone ?? 0) / friend.bytesTotal) * 100) : 0;
</script>

<Card>
  <h2>What you offered</h2>
  {#if p2pOffers.outgoing.length === 0}
    <p class="muted">You have not offered anything. Use Send to friend on a game or an extension, or Send a game on a friend's profile.</p>
  {:else}
    <ul>
      {#each p2pOffers.outgoing as offer (offer.share)}
        <li>
          <div class="head">
            <h3>{offer.title}</h3>
            <Pill>{offer.kind}</Pill>
            {#if offer.version}<span class="mono muted">{offer.version}</span>{/if}
            <Button
              size="sm"
              disabled={p2pOffers.isPending(`withdraw:${offer.share}:`)}
              onclick={() => void p2pOffers.withdraw(offer.share)}
            >
              Withdraw
            </Button>
          </div>
          {#if offer.withdrawn}
            <p class="muted" role="status">
              Paused while the game runs or an emulator is applied.
              {#if offer.withdrawnReason}<span class="mono">{offer.withdrawnReason}</span>{/if}
            </p>
          {/if}
          <ul class="friends">
            {#each offer.friends as friend (friend.deviceId)}
              <li>
                <span>{recipient(friend)}</span>
                <span class="muted">offered {formatDate(friend.offeredAt)}, expires {formatDate(friend.expiresAt)}</span>
                {#if friend.bytesTotal}
                  <progress
                    max={friend.bytesTotal}
                    value={friend.bytesDone ?? 0}
                    aria-label="Upload to {recipient(friend)}"
                  ></progress>
                  {#if sent(friend)}
                    <Pill tone="installed">Sent</Pill>
                  {:else}
                    <span class="muted">Sending {percent(friend)}%</span>
                  {/if}
                  <span class="mono muted">{formatBytes(friend.bytesDone ?? 0)} / {formatBytes(friend.bytesTotal)}</span>
                {/if}
                <Button
                  size="sm"
                  variant="ghost"
                  disabled={p2pOffers.isPending(`withdraw:${offer.share}:${friend.deviceId}`)}
                  onclick={() => void p2pOffers.withdraw(offer.share, friend.deviceId)}
                >
                  Withdraw
                </Button>
              </li>
            {/each}
          </ul>
          {#if p2pOffers.errors[`withdraw:${offer.share}:`]}
            <Notice tone="error">{p2pErrorText(p2pOffers.errors[`withdraw:${offer.share}:`] ?? null)}</Notice>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</Card>

<style>
  ul {
    display: grid;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }

  li {
    padding-top: var(--space-2);
    border-top: 1px solid var(--border-subtle);
  }

  .friends li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-3);
    padding: var(--space-1) 0 0;
    border: 0;
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .head h3 {
    flex: 1;
  }

  p {
    margin: var(--space-1) 0;
  }

  progress {
    width: 8rem;
  }
</style>
