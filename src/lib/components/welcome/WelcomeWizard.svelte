<script lang="ts">
  import X from 'lucide-svelte/icons/x';
  import { onMount } from 'svelte';
  import { userIdentity, type WelcomePath } from '../../stores/user-identity.svelte';
  import type { JoinRequest } from '../../user-identity-types';
  import Dialog from '../patterns/Dialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import StepChoose from './StepChoose.svelte';
  import StepExtras from './StepExtras.svelte';
  import StepGames from './StepGames.svelte';
  import StepJoinConnect from './StepJoinConnect.svelte';
  import StepJoinSync from './StepJoinSync.svelte';
  import StepJoinWait from './StepJoinWait.svelte';
  import StepKit from './StepKit.svelte';
  import StepName from './StepName.svelte';
  import StepRestore from './StepRestore.svelte';

  type Step =
    | 'choose' | 'name' | 'kit' | 'restore' | 'connect' | 'wait' | 'syncing' | 'games' | 'extras';

  const TITLES: Record<Step, [string, string?]> = {
    choose: ['Welcome to Lapis', 'Do you already use Lapis somewhere else?'],
    name: ['Your name', 'This is how you appear to friends.'],
    kit: ['Recovery kit', 'Optional, but the only way back if you lose every device.'],
    restore: ['Restore from a recovery kit', 'Your data arrives later from your other devices or clouds.'],
    connect: ['First connect this device to your others'],
    wait: ['Approve on your other device'],
    syncing: ['Joining your identity'],
    games: ['Your games', 'Step 2 of 3. You can skip this.'],
    extras: ['Extras', 'Step 3 of 3. You can skip this.'],
  };
  const START: Record<WelcomePath, Step> = { new: 'name', join: 'connect', restore: 'restore' };

  let dialog = $state<Dialog>();
  let step = $state<Step>(userIdentity.startAt ? START[userIdentity.startAt] : 'choose');
  let request = $state<JoinRequest | null>(null);
  let notice = $state<string | null>(null);
  const [title, lede] = $derived(TITLES[step]);

  onMount(() => dialog?.show());

  // The other device approved: the identity is ready, and the first data is on its way. After a
  // restart the grant can also arrive while the connect step is showing.
  $effect(() => {
    if ((step === 'wait' || step === 'connect') && userIdentity.state?.state === 'ready') step = 'syncing';
  });

  function withdraw(): void {
    if (request && userIdentity.state?.state !== 'ready') void userIdentity.cancelJoin(request.requestId);
    request = null;
  }

  function back(): void {
    withdraw();
    notice = null;
    step = 'choose';
  }

  function pick(path: WelcomePath): void {
    notice = null;
    step = START[path];
  }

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
  onclose={() => {
    withdraw();
    userIdentity.close();
  }}
>
  <div class="close">
    <Button variant="ghost" icon={X} aria-label="Close" onclick={() => dialog?.close()} />
  </div>
  {#if step === 'choose'}
    {#if notice}<Notice tone="error" boxed>{notice}</Notice>{/if}
    <StepChoose onpick={pick} />
  {:else if step === 'name'}
    <StepName onback={back} ondone={() => (step = 'kit')} />
  {:else if step === 'kit'}
    <StepKit ondone={() => (step = 'games')} />
  {:else if step === 'restore'}
    <StepRestore onback={back} ondone={() => (step = 'games')} />
  {:else if step === 'connect'}
    {#if userIdentity.joinNotice}<Notice tone="warn" boxed>{userIdentity.joinNotice}</Notice>{/if}
    <StepJoinConnect
      onback={back}
      onsent={(sent) => {
        request = sent;
        step = 'wait';
      }}
      ontoomany={(message) => {
        notice = message;
        step = 'choose';
      }}
    />
  {:else if step === 'wait' && request}
    <StepJoinWait
      {request}
      oncancel={back}
      onrestart={() => {
        request = null;
        step = 'connect';
      }}
    />
  {:else if step === 'syncing'}
    <StepJoinSync ondone={() => (step = 'games')} />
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
