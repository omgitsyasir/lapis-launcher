<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import type { SetupReason } from '../../stores/setup-flow.svelte';
  import { Wizard } from '../../stores/wizard.svelte';
  import StepAchievements from './StepAchievements.svelte';
  import StepAdd from './StepAdd.svelte';
  import StepDetect from './StepDetect.svelte';
  import StepFolder from './StepFolder.svelte';
  import StepMatch from './StepMatch.svelte';
  import StepPending from './StepPending.svelte';
  import StepPlay from './StepPlay.svelte';
  import StepReview from './StepReview.svelte';
  import StepSaves from './StepSaves.svelte';
  import WizardFooter from './WizardFooter.svelte';
  import WizardStepper from './WizardStepper.svelte';

  let { id, reason }: { id: string | null; reason: SetupReason } = $props();

  // svelte-ignore state_referenced_locally -- the host remounts the dialog when these change
  const wiz = new Wizard(reason, id);
  let dialog = $state<HTMLDialogElement>();
  let opener: HTMLElement | null = null;

  onMount(() => {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    dialog?.showModal();
    void wiz.open();
  });
  onDestroy(() => opener?.focus());
</script>

<dialog
  bind:this={dialog}
  aria-label={wiz.heading}
  oncancel={(event) => {
    if (wiz.busy === 'applying' || wiz.busy === 'adding') event.preventDefault();
  }}
  onclose={() => wiz.closed()}
>
  <h2>{wiz.heading}</h2>
  <p class="muted">
    {wiz.mode === 'add' ? 'Nothing is created until the Add step.' : 'Nothing is changed until you apply.'}
  </p>
  <WizardStepper steps={wiz.steps} current={wiz.step} />
  <div class="body">
    {#if wiz.busy === 'loading'}
      <p class="muted" role="status">Loading…</p>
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
      <StepPending kind="configs" />
    {:else}
      <StepReview {wiz} />
    {/if}
  </div>
  {#if wiz.error}
    <p class="error" role="alert">{wiz.error}</p>
  {/if}
  <WizardFooter {wiz} />
</dialog>

<style>
  dialog {
    width: min(42rem, 100vw - 2rem);
    max-height: calc(100vh - 2rem);
    margin: auto;
    padding: 1.25rem;
    overflow-y: auto;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  dialog > :global(*) {
    margin-top: 0.75rem;
  }

  h2 {
    margin-top: 0;
  }

  .body {
    display: grid;
    gap: 0.75rem;
    min-height: 8rem;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
