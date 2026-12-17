<script lang="ts">
  import { friendErrorText } from '../../friend-errors';
  import { FRIENDS_LATER_TEXT } from '../../friends-availability';
  import { friends } from '../../stores/friends.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import Skeleton from '../patterns/Skeleton.svelte';
  import Button from '../ui/Button.svelte';
  import AcceptInviteDialog from './AcceptInviteDialog.svelte';
  import BlockedSection from './BlockedSection.svelte';
  import FriendProfileDialog from './FriendProfileDialog.svelte';
  import FriendRow from './FriendRow.svelte';
  import InviteDialog from './InviteDialog.svelte';
  import RequestsSection from './RequestsSection.svelte';

  let invite = $state<ReturnType<typeof InviteDialog>>();
  let accept = $state<ReturnType<typeof AcceptInviteDialog>>();
  const list = $derived(friends.groups.friends);
  const later = $derived(friends.availability === 'later');

  // "Last seen 3 d ago" stays right while the page is open.
  $effect(() => {
    const timer = setInterval(() => (friends.now = Date.now()), 30_000);
    return () => clearInterval(timer);
  });
</script>

<section class="panel">
  <SectionHeader title="Friends">
    {#snippet actions()}
      {#if !later}
        <Button onclick={() => accept?.show()}>Add with a code</Button>
        <Button variant="primary" onclick={() => invite?.show()}>Invite a friend</Button>
      {/if}
    {/snippet}
  </SectionHeader>

  {#if friends.error}
    <Notice tone="error">{friendErrorText(friends.error)}</Notice>
  {/if}
  {#if later}
    <Notice tone="info" role="note">{FRIENDS_LATER_TEXT}</Notice>
  {:else if !friends.loaded}
    <div class="loading" role="status" aria-label="Loading friends">
      <Skeleton height="3.5rem" />
      <Skeleton height="3.5rem" />
    </div>
  {:else}
    <RequestsSection />
    <h3 id="friends-list-title">Friends ({list.length})</h3>
    {#if list.length === 0}
      <EmptyState
        text="No friends yet."
        hint="Make an invite and send it to someone, or paste the one you were sent."
      />
    {:else}
      <ul aria-labelledby="friends-list-title">
        {#each list as row (row.userId)}
          <li><FriendRow {row} /></li>
        {/each}
      </ul>
    {/if}
    <BlockedSection />
  {/if}
</section>

<InviteDialog bind:this={invite} />
<AcceptInviteDialog bind:this={accept} />
<FriendProfileDialog />

<style>
  .panel {
    display: grid;
    gap: var(--space-3);
    margin-bottom: var(--space-5);
  }

  .loading {
    display: grid;
    gap: var(--space-2);
  }

  h3 {
    margin: 0;
  }
</style>
