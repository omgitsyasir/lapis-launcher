<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import type { SetupReason } from '../../stores/setup-flow.svelte';
  import { Wizard } from '../../stores/wizard.svelte';
  import StepAchievements from './StepAchievements.svelte';
  import StepAdd from './StepAdd.svelte';
  import StepConfigs from './StepConfigs.svelte';
  import StepDetect from './StepDetect.svelte';
  import StepFolder from './StepFolder.svelte';
  import StepMatch from './StepMatch.svelte';
  import StepPlay from './StepPlay.svelte';
  import StepReview from './StepReview.svelte';
  import StepSaves from './StepSaves.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import WizardFooter from './WizardFooter.svelte';
  import WizardStepper from './WizardStepper.svelte';

  let { id, reason }: { id: string | null; reason: SetupReason } = $props();

  // svelte-ignore state_referenced_locally -- the host remounts the dialog when these change
  const wiz = new Wizard(reason, id);
  let dialog = $state<ReturnType<typeof Dialog>>();
  let opener: HTMLElement | null = null;

  onMount(() => {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    dialog?.show();
    void wiz.open();
  });
  onDestroy(() => opener?.focus());
</script>

<Dialog
  bind:this={dialog}
  size="lg"
  title={wiz.heading}
  lede={wiz.mode === 'add' ? 'Nothing is created until the Add step.' : 'Nothing is changed until you apply.'}
  oncancel={(event) => {
    if (wiz.busy === 'applying' || wiz.busy === 'adding') event.preventDefault();
  }}
  onclose={() => wiz.closed()}
>
  <WizardStepper steps={wiz.steps} current={wiz.step} />
  <div class="body">
    {#if wiz.busy === 'loading'}
      <EmptyState status text="Loading…" />
    {:else if wiz.step === 'folder'}
      <StepFolder {wiz} />
    {:else if wiz.step === 'detect'}
      <StepDetect {wiz} />
    {:else if wiz.step === 'play'}
      <StepPlay {wiz} />
    {:else if wiz.step === 'match'}
      <StepMatch {wiz} />
    {:else if wiz.step === 'add'}
      <StepAdd {wiz} />
    {:else if wiz.step === 'saves'}
      <StepSaves {wiz} />
    {:else if wiz.step === 'achievements'}
      <StepAchievements {wiz} />
    {:else if wiz.step === 'configs'}
      <StepConfigs {wiz} />
    {:else}
      <StepReview {wiz} />
    {/if}
  </div>
  {#if wiz.error}
    <Notice tone="error">{wiz.error}</Notice>
  {/if}
  {#snippet footer()}
    <WizardFooter {wiz} />
  {/snippet}
</Dialog>

<style>
  .body {
    display: grid;
    gap: var(--space-3);
    min-height: 8rem;
  }
</style>
