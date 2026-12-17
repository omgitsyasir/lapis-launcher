<script lang="ts">
  import Sparkles from 'lucide-svelte/icons/sparkles';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  const gate = $derived(userIdentity.gate);
</script>

{#if gate === 'prompt' && ui.view.kind === 'library'}
  <section class="prompt" aria-label="Set up your identity">
    <div>
      <h2>Set up your identity</h2>
      <Notice tone="info" role="note">Get a profile and friends. Nothing is made until you continue.</Notice>
    </div>
    <div class="row">
      <Button icon={Sparkles} onclick={() => userIdentity.open()}>Set up</Button>
      <Button variant="ghost" onclick={() => userIdentity.close()}>Not now</Button>
    </div>
  </section>
{:else if gate === 'finish'}
  <div class="finish">
    <Button size="sm" variant="ghost" onclick={() => userIdentity.open()}>Finish setup</Button>
  </div>
{/if}

<style>
  .prompt {
    display: grid;
    gap: var(--space-3);
    margin: var(--space-3) var(--space-4) 0;
    padding: var(--space-3) var(--space-4);
    background: var(--bg-elevated);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  h2 {
    margin-bottom: var(--space-1);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .finish {
    display: flex;
    justify-content: flex-end;
    padding: var(--space-1) var(--space-4) 0;
  }
</style>
