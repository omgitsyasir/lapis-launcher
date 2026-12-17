<script lang="ts">
  import { ONLINE_HINT, type FriendRow } from '../../friend-rows';
  import { friendView } from '../../stores/friend-view.svelte';
  import { friends } from '../../stores/friends.svelte';
  import Pill from '../ui/Pill.svelte';
  import FriendAvatar from './FriendAvatar.svelte';

  let { row }: { row: FriendRow } = $props();

  const sameSteam = $derived(
    friends.collisions.some((item) => item.namespace === 'steam' && item.friendUserId === row.userId),
  );
</script>

<button type="button" class="row" onclick={() => friendView.open(row.userId)}>
  <FriendAvatar hash={row.avatarHash} name={row.label} accent={row.accent} />
  <span class="text">
    <span class="top">
      <span class="label">{row.label}</span>
      {#if row.showFingerprint}<span class="mono muted">· {row.fingerprint}</span>{/if}
      {#if row.viaRelay}<span class="hint">Passed on</span>{/if}
      {#if row.pendingRotation}<Pill tone="warn">Identity changed</Pill>{/if}
      {#if sameSteam}<Pill tone="warn">Same Steam ID</Pill>{/if}
    </span>
    {#if row.nickname}<span class="hint real">{row.name}</span>{/if}
    <span class="status">
      <span class={['dot', row.presence]} aria-hidden="true"></span>
      <span class={['presence', row.presence]} title={row.presence === 'away' ? undefined : ONLINE_HINT}>
        {row.lastSeenText}
      </span>
      {#if row.statusText}<span class="muted clamp">{row.statusText}</span>{/if}
    </span>
  </span>
</button>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    padding: var(--space-2) var(--space-3);
    border-radius: calc(var(--radius-base) * 0.75);
    text-align: left;
  }

  .row:hover {
    background: var(--bg-hover);
  }

  .text {
    display: grid;
    gap: 0.125rem;
    min-width: 0;
    flex: 1;
  }

  .top,
  .status {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
  }

  .label {
    font-weight: 600;
  }

  .real {
    margin: 0;
  }

  .dot {
    flex-shrink: 0;
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    background: var(--text-muted);
  }

  .dot.online {
    background: var(--tone-green);
  }

  .dot.inGame {
    background: var(--accent);
  }

  .presence {
    flex-shrink: 0;
    font-size: var(--text-sm);
    color: var(--text-muted);
  }

  .presence.online {
    color: var(--tone-green);
  }

  .presence.inGame {
    color: var(--accent);
  }

  .clamp {
    min-width: 0;
    overflow: hidden;
    font-size: var(--text-sm);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
