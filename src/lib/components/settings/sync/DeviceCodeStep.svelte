<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import Copy from 'lucide-svelte/icons/copy';
  import { api, toEngineError } from '../../../api';
  import { copyText } from '../../../p2p-status';
  import type { PairingInfo } from '../../../p2p-types';
  import { p2p } from '../../../stores/p2p.svelte';
  import { countdown } from '../../../sync-logic';
  import type { EngineError } from '../../../types';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import Button from '../../ui/Button.svelte';

  /** Called when the other device finishes pairing while the code is showing. */
  let { onlinked }: { onlinked: (message: string) => void } = $props();

  let code = $state<PairingInfo | null>(null);
  let link = $state<PairingInfo | null>(null);
  let error = $state<EngineError | null>(null);
  let now = $state(Date.now());

  const left = $derived(code ? countdown(code.expiresAt, now) : null);
  // A notice that was already there when the code appeared is not about this code.
  const before = p2p.pairNotice;

  onMount(() => {
    void start();
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });

  onDestroy(() => void cancel());

  $effect(() => {
    const notice = p2p.pairNotice;
    if (notice && notice !== before && notice.ok) onlinked(notice.message);
  });

  async function start(): Promise<void> {
    error = null;
    try {
      [code, link] = await Promise.all([api.p2pDevicePairStart('code'), api.p2pDevicePairStart('invite')]);
      now = Date.now();
    } catch (caught) {
      error = toEngineError(caught);
    }
  }

  async function cancel(): Promise<void> {
    const sessions = [code, link].filter((item): item is PairingInfo => item !== null);
    code = link = null;
    await Promise.all(sessions.map((item) => api.p2pDevicePairCancel(item.sessionId).catch(() => undefined)));
  }

  async function renew(): Promise<void> {
    await cancel();
    await start();
  }
</script>

<p class="hint">
  On your other device, open Settings, then Devices & sync, then Add my device, and enter this code or
  open the link.
</p>
{#if error}
  <ProblemRow message={error.message} code={error.code} fixLabel="Try again" onfix={() => void start()} />
{:else if code && left}
  <p class="code mono" aria-label="Device code">{code.code}</p>
  <div class="line">
    <Button size="sm" icon={Copy} onclick={() => copyText(code?.code ?? '')}>Copy code</Button>
    <span class="muted" role="timer">
      {left.expired ? 'This code has expired.' : `Expires in ${left.text}`}
    </span>
    {#if left.expired}<Button size="sm" onclick={() => void renew()}>Get a new code</Button>{/if}
  </div>
  {#if link?.uri}
    <div class="line">
      <span class="uri mono">{link.uri}</span>
      <Button size="sm" icon={Copy} aria-label="Copy invite link" onclick={() => copyText(link?.uri ?? '')}>
        Copy link
      </Button>
    </div>
  {/if}
{:else}
  <p class="muted" role="status">Getting a code…</p>
{/if}

<style>
  p {
    margin: 0;
  }

  .code {
    font-size: 2rem;
    letter-spacing: 0.15em;
    overflow-wrap: anywhere;
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  .uri {
    flex: 1 1 12rem;
    min-width: 0;
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }
</style>
