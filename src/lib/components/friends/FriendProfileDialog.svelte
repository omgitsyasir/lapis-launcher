<script lang="ts">
  import Send from 'lucide-svelte/icons/send';
  import { friendSend } from '../../stores/friend-send.svelte';
  import { friendView, type FriendProfileTab } from '../../stores/friend-view.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import Button from '../ui/Button.svelte';
  import CollisionNotice from './CollisionNotice.svelte';
  import CompareTab from './CompareTab.svelte';
  import FriendAvatar from './FriendAvatar.svelte';
  import ProfileFacts from './ProfileFacts.svelte';
  import RotationNotice from './RotationNotice.svelte';
  import SendGameDialog from './SendGameDialog.svelte';

  const TABS: { id: FriendProfileTab; label: string }[] = [
    { id: 'profile', label: 'Profile' },
    { id: 'compare', label: 'Compare stats' },
  ];

  let dialog = $state<ReturnType<typeof Dialog>>();
  const row = $derived(friendView.row);

  // The dialog follows the store: open while a friend is chosen, closed when they go away.
  $effect(() => {
    if (friendView.target && row) dialog?.show();
    else if (friendView.target) friendView.close();
    else dialog?.close();
  });

  function onkeydown(event: KeyboardEvent): void {
    const step = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0;
    if (step === 0) return;
    event.preventDefault();
    const at = TABS.findIndex((tab) => tab.id === friendView.tab);
    const next = TABS[(at + step + TABS.length) % TABS.length];
    if (!next) return;
    friendView.tab = next.id;
    document.getElementById(`friend-tab-${next.id}`)?.focus();
  }
</script>

<Dialog bind:this={dialog} size="lg" title={row?.label ?? 'Friend'} onclose={() => friendView.close()}>
  {#if row}
    <div class="head">
      <FriendAvatar hash={row.avatarHash} name={row.label} accent={row.accent} size="lg" />
      <div>
        {#if row.nickname}<p class="hint">{row.name}</p>{/if}
        <p class="mono muted">ID {row.fingerprint}</p>
        <p class={['presence', row.presence]}>{row.lastSeenText}</p>
      </div>
    </div>
    <RotationNotice {row} />
    <CollisionNotice userId={row.userId} />
    <div class="tabs" role="tablist" aria-label="Profile or compare stats" tabindex="-1" {onkeydown}>
      {#each TABS as tab (tab.id)}
        <button
          type="button"
          role="tab"
          id="friend-tab-{tab.id}"
          aria-controls="friend-panel"
          aria-selected={friendView.tab === tab.id}
          tabindex={friendView.tab === tab.id ? 0 : -1}
          onclick={() => (friendView.tab = tab.id)}
        >
          {tab.label}
        </button>
      {/each}
    </div>
    <div id="friend-panel" role="tabpanel" aria-labelledby="friend-tab-{friendView.tab}">
      {#if friendView.tab === 'profile'}
        <ProfileFacts {row} />
      {:else}
        <CompareTab {row} />
      {/if}
    </div>
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => friendView.close()}>Close</Button>
    {#if row?.state === 'friend'}
      <Button icon={Send} onclick={() => friendSend.open({ friendId: row.userId })}>Send a game</Button>
    {/if}
  {/snippet}
</Dialog>
<SendGameDialog mode="friend" />

<style>
  .head {
    display: flex;
    align-items: center;
    gap: var(--space-4);
  }

  p {
    margin: 0;
  }

  .presence {
    color: var(--text-muted);
  }

  .presence.online {
    color: var(--tone-green);
  }

  .presence.inGame {
    color: var(--accent);
  }

  .tabs {
    display: inline-flex;
    align-self: flex-start;
    gap: 2px;
    padding: 2px;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.9);
  }

  .tabs button {
    min-height: 1.75rem;
    padding: 0 var(--space-4);
    border-radius: calc(var(--radius-base) * 0.7);
    color: var(--text-secondary);
    font-weight: 500;
  }

  .tabs button:hover {
    background: var(--bg-hover);
  }

  .tabs button[aria-selected='true'] {
    background: var(--bg-active);
    color: var(--text-primary);
  }
</style>
