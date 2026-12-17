<script lang="ts">
  import type { EngineError } from '../../types';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import WelcomeActions from './WelcomeActions.svelte';

  let { ondone, onback }: { ondone: () => void; onback: () => void } = $props();

  let name = $state('');
  let busy = $state(false);
  let error = $state<EngineError | null>(null);

  const valid = $derived(name.trim().length >= 1 && name.length <= 64);

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!valid || busy) return;
    busy = true;
    error = await userIdentity.createNew(name);
    busy = false;
    if (!error) ondone();
  }
</script>

<form onsubmit={submit}>
  <label>
    <span>Your name</span>
    <input bind:value={name} required maxlength="64" autocomplete="off" placeholder="What friends will see" />
  </label>
  <p class="hint">Nothing is made until you continue. You can change the name later.</p>
  {#if error}<Notice tone="error" boxed {error} />{/if}
  <WelcomeActions>
    <Button variant="ghost" disabled={busy} onclick={onback}>Back</Button>
    <Button variant="primary" type="submit" disabled={!valid || busy}>
      {busy ? 'Creating…' : 'Create my identity'}
    </Button>
  </WelcomeActions>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  label {
    display: grid;
    gap: var(--space-1);
  }

  p {
    margin: 0;
  }
</style>
