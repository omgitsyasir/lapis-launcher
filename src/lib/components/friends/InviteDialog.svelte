<script lang="ts">
  import { DEFAULT_INVITE_TTL_SECONDS, INVITE_TTL_OPTIONS, expiryText } from '../../friend-invite';
  import { friendErrorText, transportFailedView } from '../../friend-errors';
  import { copyText } from '../../p2p-status';
  import { friendInvites } from '../../stores/friend-invites.svelte';
  import { friends } from '../../stores/friends.svelte';
  import { sync } from '../../stores/sync.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import Button from '../ui/Button.svelte';

  let dialog = $state<ReturnType<typeof Dialog>>();
  let ttl = $state(DEFAULT_INVITE_TTL_SECONDS);
  let copied = $state<'link' | 'code' | null>(null);
  /** The engine call made last, so Try again repeats exactly it. */
  let lastCall: () => Promise<void> = async () => {};

  function run(call: () => Promise<void>): void {
    lastCall = call;
    void call();
  }

  const create = (seconds: number): void => run(() => friendInvites.create(seconds));
  const cancel = (inviteId: string): void => run(() => friendInvites.cancel(inviteId));

  export function show(): void {
    friendInvites.reset();
    ttl = DEFAULT_INVITE_TTL_SECONDS;
    void friendInvites.refresh();
    dialog?.show();
  }

  const created = $derived(friendInvites.created);
  const error = $derived(friendInvites.error);

  function copy(kind: 'link' | 'code', text: string): void {
    copyText(text);
    copied = kind;
    setTimeout(() => (copied = null), 1500);
  }
</script>

<Dialog
  bind:this={dialog}
  size="md"
  title="Invite a friend"
  lede="Send this to one person. They paste it in Add with a code."
  onclose={() => friendInvites.reset()}
>
  {#if created}
    <label>
      Link
      <input class="mono" readonly value={created.text} onfocus={(event) => event.currentTarget.select()} />
    </label>
    <div><Button size="sm" onclick={() => copy('link', created.text)}>{copied === 'link' ? 'Copied' : 'Copy link'}</Button></div>
    <label>
      Code
      <input class="mono" readonly value={created.payload} onfocus={(event) => event.currentTarget.select()} />
    </label>
    <div><Button size="sm" onclick={() => copy('code', created.payload)}>{copied === 'code' ? 'Copied' : 'Copy code'}</Button></div>
    <p class="hint">One use only. Both of you must accept. {expiryText(created.expiresAtMs, friends.now)}.</p>
    <p class="hint">You can see or cancel open invites here until they expire.</p>
  {:else}
    <label>
      Lasts for
      <select bind:value={ttl}>
        {#each INVITE_TTL_OPTIONS as option (option.seconds)}
          <option value={option.seconds}>{option.label}</option>
        {/each}
      </select>
    </label>
    {#if friendInvites.open.length > 0}
      <div>
        <p class="title">Open invites ({friendInvites.open.length})</p>
        <ul>
          {#each friendInvites.open as invite (invite.inviteId)}
            <li>
              <span class="hint">{expiryText(invite.expiresAtMs, friends.now)}.</span>
              <Button size="sm" onclick={() => cancel(invite.inviteId)}>Cancel</Button>
            </li>
          {/each}
        </ul>
      </div>
    {/if}
  {/if}
  {#if error?.code === 'friends.transportFailed'}
    {@const view = transportFailedView(error)}
    <ProblemRow
      message={view.text}
      code={view.detail ?? undefined}
      fixLabel={view.retry ? 'Try again' : undefined}
      onfix={() => void lastCall()}
    />
  {:else if error}
    <Notice tone="error">{friendErrorText(error)}</Notice>
    {#if error.code === 'friends.noTransport'}
      <div>
        <Button
          size="sm"
          onclick={() => {
            dialog?.close();
            sync.openExtensions();
          }}
        >
          Open Extensions
        </Button>
      </div>
    {/if}
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Close</Button>
    {#if created}
      <Button onclick={() => cancel(created.inviteId)}>Cancel this invite</Button>
      <Button variant="primary" onclick={() => friendInvites.reset()}>Make another</Button>
    {:else}
      <Button variant="primary" disabled={friendInvites.busy} onclick={() => create(ttl)}>
        Create invite
      </Button>
    {/if}
  {/snippet}
</Dialog>

<style>
  label {
    display: grid;
    gap: var(--space-1);
    font-weight: 600;
  }

  label input,
  label select {
    font-weight: 400;
  }

  p {
    margin: 0;
  }

  .title {
    margin-bottom: var(--space-1);
    font-weight: 600;
  }

  ul {
    display: grid;
    gap: var(--space-2);
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }
</style>
