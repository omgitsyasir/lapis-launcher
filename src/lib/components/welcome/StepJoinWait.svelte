<script lang="ts">
  import { copyText } from '../../p2p-status';
  import { copyableJoinCode, countdown, formatJoinCode, identityErrorText } from '../../join-code';
  import { api, toEngineError } from '../../api';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import type { JoinRequest } from '../../user-identity-types';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import WelcomeActions from './WelcomeActions.svelte';

  type Props = {
    request: JoinRequest;
    oncancel: () => void;
    /** Start again from the connect step. */
    onrestart: () => void;
  };

  let { request, oncancel, onrestart }: Props = $props();

  let now = $state(Date.now());
  let problem = $state<string | null>(null);
  const left = $derived(request.expiresAtMs - now);
  const expired = $derived(left <= 0);

  $effect(() => {
    if (problem) return;
    const timer = setInterval(() => (now = Date.now()), 500);
    return () => clearInterval(timer);
  });

  // At zero the engine has the last word: the grant may have arrived just in time.
  $effect(() => {
    if (!expired || problem) return;
    void api.completeJoin(request.requestId).then(
      (state) => {
        if (state.state === 'ready') return userIdentity.changed(state);
        userIdentity.joinExpired();
        problem = identityErrorText({ code: 'identity.joinExpired', message: 'This request expired.' });
      },
      (caught) => {
        userIdentity.joinExpired();
        problem = identityErrorText(toEngineError(caught));
      },
    );
  });
</script>

{#if problem}
  <Notice tone="error" boxed>{problem}</Notice>
  <WelcomeActions>
    <Button variant="primary" onclick={onrestart}>Start again</Button>
  </WelcomeActions>
{:else}
  <p>Type this code there when it asks.</p>
  <p class="code mono" aria-label="Verification code">{formatJoinCode(request.code)}</p>
  <div class="row">
    <Button onclick={() => copyText(copyableJoinCode(request.code))}>Copy</Button>
    <span class="muted mono" role="timer">Expires in {countdown(left)}</span>
  </div>
  <p class="muted" role="status">Waiting for approval on your other device…</p>
  <WelcomeActions>
    <Button variant="ghost" onclick={oncancel}>Cancel</Button>
  </WelcomeActions>
{/if}

<style>
  p {
    margin: 0;
  }

  .code {
    padding: var(--space-3);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    font-size: 2rem;
    letter-spacing: 0.1em;
    text-align: center;
    user-select: all;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
</style>
