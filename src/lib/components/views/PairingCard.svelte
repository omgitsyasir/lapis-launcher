<script lang="ts">
  import Copy from 'lucide-svelte/icons/copy';
  import { copyText } from '../../p2p-status';
  import { p2pErrorText } from '../../p2p-errors';
  import { p2p } from '../../stores/p2p.svelte';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';

  let entry = $state('');
  let name = $state('');
  let error = $state<EngineError | null>(null);
  let now = $state(Date.now());

  let session = $derived(p2p.pairing);
  let left = $derived(session ? Math.max(0, Date.parse(session.expiresAt) - now) : 0);
  let clock = $derived(
    `${Math.floor(left / 60_000)}:${String(Math.floor((left % 60_000) / 1000)).padStart(2, '0')}`,
  );

  // One tick a second, only while a code is showing.
  $effect(() => {
    if (!session) return;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });

  async function pair(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    error = await p2p.accept(entry, name);
    if (!error) entry = name = '';
  }
</script>

<Card>
  <h2>Pair a friend</h2>
  <p class="muted">Both devices must confirm each other. A friend can only receive what you send them.</p>
  <div class="buttons">
    <Button disabled={p2p.isPending('pair-start')} onclick={() => void p2p.startPairing('code')}>
      Get a pairing code
    </Button>
    <Button disabled={p2p.isPending('pair-start')} onclick={() => void p2p.startPairing('invite')}>
      Get an invite link
    </Button>
  </div>
  {#if session}
    <div class="session" role="status">
      {#if session.code}
        <p class="code mono">{session.code}</p>
      {:else if session.uri}
        <p class="uri">
          <span class="mono">{session.uri}</span>
          <Button size="sm" icon={Copy} aria-label="Copy invite link" onclick={() => copyText(session.uri ?? '')} />
        </p>
      {/if}
      <p class="muted">
        {left > 0 ? `Expires in ${clock}` : 'This has expired. Get a new one.'}
      </p>
      <Button size="sm" onclick={() => void p2p.cancelPairing()}>Cancel</Button>
    </div>
  {/if}
  {#if p2p.pairNotice}
    <p class={p2p.pairNotice.ok ? '' : 'error'} role="status">{p2p.pairNotice.message}</p>
  {/if}

  <form onsubmit={pair}>
    <h3>Enter a code or link</h3>
    <input bind:value={entry} required placeholder="Code or lapis://pair link" aria-label="Pairing code or link" />
    <input bind:value={name} placeholder="Friend name (optional)" aria-label="Friend name" />
    <Button variant="primary" type="submit" disabled={p2p.isPending('pair-accept') || !entry.trim()}>
      {p2p.isPending('pair-accept') ? 'Pairing…' : 'Pair'}
    </Button>
  </form>
  {#if error}
    <p class="error" role="alert">{p2pErrorText(error)}</p>
  {/if}
</Card>

<style>
  p {
    margin: 0.375rem 0;
    overflow-wrap: anywhere;
  }

  .buttons,
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    margin-top: 0.625rem;
  }

  form h3 {
    flex-basis: 100%;
  }

  form input {
    flex: 1 1 12rem;
    min-width: 0;
  }

  .session {
    margin-top: 0.75rem;
    padding: 0.75rem;
    background: var(--bg-elevated);
    border-radius: calc(var(--radius-base) * 0.75);
  }

  .code {
    font-size: 2rem;
    letter-spacing: 0.15em;
  }

  .uri {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .error {
    color: var(--status-error);
  }
</style>
