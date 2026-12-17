<script lang="ts">
  import X from 'lucide-svelte/icons/x';
  import { onMount } from 'svelte';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import Button from '../ui/Button.svelte';
  import StepExtras from './StepExtras.svelte';
  import StepGames from './StepGames.svelte';
  import StepName from './StepName.svelte';

  type Step = 'name' | 'games' | 'extras';

  const TITLES: Record<Step, [string, string]> = {
    name: ['Your name', 'This is how you appear to friends.'],
    games: ['Your games', 'Step 2 of 3. You can skip this.'],
    extras: ['Extras', 'Step 3 of 3. You can skip this.'],
  };

  let dialog = $state<Dialog>();
  let step = $state<Step>('name');
  const [title, lede] = $derived(TITLES[step]);

  onMount(() => dialog?.show());

  const finish = (): void => {
    userIdentity.finish();
    dialog?.close();
  };
</script>

<Dialog
  bind:this={dialog}
  size="md"
  {title}
  {lede}
  label="Welcome to Lapis"
  onclose={() => userIdentity.close()}
>
  <div class="close">
    <Button variant="ghost" icon={X} aria-label="Close" onclick={() => dialog?.close()} />
  </div>
  {#if step === 'name'}
    <StepName ondone={() => (step = 'games')} />
  {:else if step === 'games'}
    <StepGames ondone={() => (step = 'extras')} />
  {:else}
    <StepExtras ondone={finish} />
  {/if}
</Dialog>

<style>
  .close {
    position: absolute;
    top: var(--space-3);
    right: var(--space-3);
  }
</style>
