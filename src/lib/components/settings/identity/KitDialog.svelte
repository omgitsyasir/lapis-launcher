<script lang="ts">
  import { onMount } from 'svelte';
  import { identityErrorText } from '../../../join-code';
  import { copyText } from '../../../p2p-status';
  import { userIdentity } from '../../../stores/user-identity.svelte';
  import Dialog from '../../patterns/Dialog.svelte';
  import Notice from '../../patterns/Notice.svelte';
  import Button from '../../ui/Button.svelte';

  const MIN = 12;
  let { onclose }: { onclose: () => void } = $props();

  let dialog = $state<Dialog>();
  let stage = $state<'confirm' | 'passphrase' | 'kit'>('confirm');
  let passphrase = $state('');
  let again = $state('');
  let text = $state('');
  let saved = $state(false);
  let busy = $state(false);
  let problem = $state<string | null>(null);

  const mismatch = $derived(
    passphrase.length < MIN ? identityErrorText({ code: 'identity.weakPassphrase', message: '' }) : passphrase !== again ? 'The two do not match.' : null,
  );

  onMount(() => dialog?.show());

  async function make(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (mismatch || busy) return;
    busy = true;
    const result = await userIdentity.makeKit(passphrase);
    busy = false;
    passphrase = '';
    again = '';
    if (result.error) {
      problem = identityErrorText(result.error);
    } else {
      text = result.text ?? '';
      stage = 'kit';
    }
  }

  function download(): void {
    const url = URL.createObjectURL(new Blob([text], { type: 'text/plain' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = 'lapis-recovery-kit.txt';
    link.click();
    URL.revokeObjectURL(url);
  }
</script>

<Dialog
  bind:this={dialog}
  title="Make a new recovery kit"
  oncancel={(event) => stage === 'kit' && !saved && event.preventDefault()}
  onclose={() => {
    text = '';
    onclose();
  }}
>
  {#if stage === 'confirm'}
    <p>
      Make a new recovery kit? Older kits still work: destroy them. A kit does not change when you
      make another; it only protects your identity if you lose every device.
    </p>
  {:else if stage === 'passphrase'}
    <form id="kit-form" onsubmit={make}>
      <label><span>Passphrase</span><input type="password" bind:value={passphrase} autocomplete="new-password" /></label>
      <label><span>Passphrase again</span><input type="password" bind:value={again} autocomplete="new-password" /></label>
      <p class="hint">{mismatch && passphrase ? mismatch : `At least ${MIN} characters. Lapis cannot recover it.`}</p>
      {#if problem}<Notice tone="error" boxed>{problem}</Notice>{/if}
    </form>
  {:else}
    <p>Keep this where only you can reach it. With the passphrase it restores your identity.</p>
    <pre class="mono kit" aria-label="Recovery kit">{text}</pre>
    <div class="row">
      <Button onclick={() => copyText(text)}>Copy</Button>
      <Button onclick={download}>Save as file</Button>
    </div>
    <label class="check"><input type="checkbox" bind:checked={saved} /><span>I saved it somewhere safe</span></label>
  {/if}
  {#snippet footer()}
    {#if stage === 'confirm'}
      <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
      <Button variant="primary" onclick={() => (stage = 'passphrase')}>Continue</Button>
    {:else if stage === 'passphrase'}
      <Button variant="ghost" disabled={busy} onclick={() => dialog?.close()}>Cancel</Button>
      <Button variant="primary" type="submit" form="kit-form" disabled={mismatch !== null || busy}>
        {busy ? 'Making…' : 'Make the kit'}
      </Button>
    {:else}
      <Button variant="primary" disabled={!saved} onclick={() => dialog?.close()}>Done</Button>
    {/if}
  {/snippet}
</Dialog>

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
