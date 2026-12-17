<script lang="ts">
  import { deviceLabel } from '../../device-label';
  import { onlyFriends, withoutIdentityPeers } from '../../friends-logic';
  import { connectionLabel, isOnline } from '../../p2p-status';
  import { p2pErrorText } from '../../p2p-errors';
  import { friends as identityFriends } from '../../stores/friends.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import { sync } from '../../stores/sync.svelte';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';

  let { title = 'Friends' }: { title?: string } = $props();

  /** Restricted peers only (so no role pill); a device still being linked belongs to My devices. */
  let friends = $derived(withoutIdentityPeers(onlyFriends(p2p.friends, sync.paired), identityFriends.list));
  let renaming = $state<string | null>(null);
  let draft = $state('');
  let error = $state<EngineError | null>(null);
  /** The friend whose removal waits for a second click. */
  let removing = $state<string | null>(null);

  async function save(deviceId: string): Promise<void> {
    error = await p2p.renameFriend(deviceId, draft);
    if (!error) renaming = null;
  }
</script>

<Card>
  <h2>{title}</h2>
  {#if friends.length === 0}
    <EmptyState text="No friends yet" hint="Add a friend above to share games with them." />
  {:else}
    <ul>
      {#each friends as friend (friend.deviceId)}
        <li>
          <div class="who">
            {#if renaming === friend.deviceId}
              <form
                onsubmit={(event) => {
                  event.preventDefault();
                  void save(friend.deviceId);
                }}
              >
                <input bind:value={draft} required aria-label="Friend name" />
                <Button size="sm" variant="primary" type="submit">Save</Button>
                <Button size="sm" onclick={() => (renaming = null)}>Cancel</Button>
              </form>
            {:else}
              <h3>{deviceLabel(friend.name, friend.deviceId)}</h3>
            {/if}
            <Pill tone={isOnline(friend.state) ? 'installed' : 'neutral'}>{connectionLabel(friend.state)}</Pill>
            <span class="mono muted">
              {friend.transport ?? ''}{friend.rttMillis === null ? '' : ` ${friend.rttMillis} ms`}
            </span>
          </div>
          {#if removing === friend.deviceId}
            <p>Remove {deviceLabel(friend.name, friend.deviceId)}? Everything you offered them is withdrawn, and you must pair again.</p>
            <div class="buttons">
              <Button
                size="sm"
                variant="primary"
                disabled={p2p.isPending(`remove:${friend.deviceId}`)}
                onclick={async () => {
                  error = await p2p.removeFriend(friend.deviceId);
                  removing = null;
                }}
              >
                Confirm removal
              </Button>
              <Button size="sm" onclick={() => (removing = null)}>Cancel</Button>
            </div>
          {:else if renaming !== friend.deviceId}
            <div class="buttons">
              <Button
                size="sm"
                onclick={() => {
                  draft = friend.name;
                  renaming = friend.deviceId;
                }}
              >
                Rename
              </Button>
              <Button size="sm" onclick={() => (removing = friend.deviceId)}>Remove</Button>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if error}
    <Notice tone="error">{p2pErrorText(error)}</Notice>
  {/if}
</Card>

<style>
  ul {
    display: grid;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-4);
    padding-top: var(--space-2);
    border-top: 1px solid var(--border-subtle);
  }

  .who,
  .buttons,
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  p {
    flex-basis: 100%;
    margin: var(--space-1) 0;
  }
</style>
