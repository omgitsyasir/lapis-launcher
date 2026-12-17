<script lang="ts">
  import { copyText } from '../../p2p-status';
  import { identityErrorText } from '../../join-code';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import WelcomeActions from './WelcomeActions.svelte';

  let { ondone }: { ondone: () => void } = $props();

  const MIN = 12;
  let making = $state(false);
  let passphrase = $state('');
  let again = $state('');
  let text = $state<string | null>(null);
  let saved = $state(false);
  let busy = $state(false);
  let problem = $state<string | null>(null);

  const problems = $derived(
    passphrase.length < MIN ? `Use at least ${MIN} characters.` : passphrase !== again ? 'The two do not match.' : null,
  );

  async function make(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (problems || busy) return;
    busy = true;
    const result = await userIdentity.makeKit(passphrase);
    busy = false;
    text = result.text;
    problem = result.error ? identityErrorText(result.error) : null;
  }

  const madeOn = (iso: string): string =>
    new Date(iso).toLocaleDateString(undefined, { dateStyle: 'long' });

  function download(kit: string): void {
    const url = URL.createObjectURL(new Blob([kit], { type: 'text/plain' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = 'lapis-recovery-kit.txt';
    link.click();
    URL.revokeObjectURL(url);
  }
</script>

{#if text !== null}
  <p>Keep this where only you can reach it. With the passphrase it restores your identity.</p>
  <pre class="mono kit" aria-label="Recovery kit">{text}</pre>
  <div class="row">
    <Button onclick={() => copyText(text ?? '')}>Copy</Button>
    <Button onclick={() => download(text ?? '')}>Save as file</Button>
  </div>
  <label class="check">
    <input type="checkbox" bind:checked={saved} />
    <span>I saved it somewhere safe</span>
  </label>
  <WelcomeActions>
    <Button variant="primary" disabled={!saved} onclick={ondone}>Next</Button>
  </WelcomeActions>
{:else if making}
  <form onsubmit={make}>
    <label>
      <span>Passphrase</span>
      <input type="password" bind:value={passphrase} autocomplete="new-password" />
    </label>
    <label>
      <span>Passphrase again</span>
      <input type="password" bind:value={again} autocomplete="new-password" />
    </label>
    <p class="hint">{problems && passphrase ? problems : `At least ${MIN} characters. Lapis cannot recover it.`}</p>
    {#if problem}<Notice tone="error" boxed>{problem}</Notice>{/if}
    <WelcomeActions>
      <Button variant="ghost" disabled={busy} onclick={() => (making = false)}>Back</Button>
      <Button variant="primary" type="submit" disabled={problems !== null || busy}>
        {busy ? 'Making…' : 'Make the kit'}
      </Button>
    </WelcomeActions>
  </form>
{:else}
  {#if userIdentity.kitMadeAt}<p class="muted">You made a kit on {madeOn(userIdentity.kitMadeAt)}.</p>{/if}
  <p>A recovery kit gets your identity back if you lose every device. You can make one later in Settings.</p>
  <WelcomeActions>
    <Button onclick={ondone}>Later</Button>
    <Button variant="primary" onclick={() => (making = true)}>Make a recovery kit now</Button>
  </WelcomeActions>
{/if}

<style>
  p,
  pre {
    margin: 0;
  }

  form {
    display: grid;
    gap: var(--space-3);
  }

  label {
    display: grid;
    gap: var(--space-1);
  }

  .check {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .kit {
    padding: var(--space-3);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    font-size: var(--text-sm);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: all;
  }

  .row {
    display: flex;
    gap: var(--space-2);
  }
</style>
