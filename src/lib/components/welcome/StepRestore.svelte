<script lang="ts">
  import { identityErrorText } from '../../join-code';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import WelcomeActions from './WelcomeActions.svelte';

  let { ondone, onback }: { ondone: () => void; onback: () => void } = $props();

  let kit = $state('');
  let passphrase = $state('');
  let busy = $state(false);
  let problem = $state<string | null>(null);
  let picker = $state<HTMLInputElement>();

  const ready = $derived(kit.trim() !== '' && passphrase !== '');

  async function load(event: Event): Promise<void> {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (file) kit = (await file.text()).trim();
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!ready || busy) return;
    busy = true;
    const error = await userIdentity.restore(kit, passphrase);
    busy = false;
    if (error) problem = identityErrorText(error);
    else ondone();
  }
</script>

<form onsubmit={submit}>
  <div class="field">
    <label for="restore-kit">Recovery kit</label>
    <textarea id="restore-kit" bind:value={kit} rows="4" spellcheck="false" autocomplete="off" class="mono"></textarea>
  </div>
  <div>
    <Button onclick={() => picker?.click()}>Load from file</Button>
    <input bind:this={picker} type="file" accept=".txt,text/plain" hidden onchange={load} />
  </div>
  <label>
    <span>Passphrase</span>
    <input type="password" bind:value={passphrase} autocomplete="off" />
  </label>
  {#if problem}<Notice tone="error" boxed>{problem}</Notice>{/if}
  <WelcomeActions>
    <Button variant="ghost" disabled={busy} onclick={onback}>Back</Button>
    <Button variant="primary" type="submit" disabled={!ready || busy}>{busy ? 'Restoring…' : 'Restore'}</Button>
  </WelcomeActions>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  label,
  .field {
    display: grid;
    gap: var(--space-1);
  }

  textarea {
    padding: 0.5rem 0.625rem;
    background: var(--bg-surface);
    color: inherit;
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
    font-size: var(--text-sm);
    resize: vertical;
  }
</style>
