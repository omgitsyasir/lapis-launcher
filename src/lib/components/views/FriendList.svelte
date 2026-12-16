<script lang="ts">
  import { connectionLabel, isOnline } from '../../p2p-status';
  import { p2pErrorText } from '../../p2p-errors';
  import { p2p } from '../../stores/p2p.svelte';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import Notice from '../patterns/Notice.svelte';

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
  <h2>Friends</h2>
  {#if p2p.friends.length === 0}
    <p class="muted">No friends yet. Pair a device above.</p>
  {:else}
    <ul>
      {#each p2p.friends as friend (friend.deviceId)}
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
              <h3>{friend.name}</h3>
            {/if}
            <Pill>{friend.role}</Pill>
            <Pill tone={isOnline(friend.state) ? 'installed' : 'neutral'}>{connectionLabel(friend.state)}</Pill>
            <span class="mono muted">
              {friend.transport ?? ''}{friend.rttMillis === null ? '' : ` ${friend.rttMillis} ms`}
            </span>
          </div>
          {#if removing === friend.deviceId}
            <p>Remove {friend.name}? Everything you offered them is withdrawn, and you must pair again.</p>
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
