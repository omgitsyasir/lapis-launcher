<script lang="ts">
  import { permissionLines, sourceLabel } from '../../extension-sections';
  import { extensionInstalls } from '../../stores/extension-installs.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';

  let dialog = $state<HTMLDialogElement>();
  let target = $derived(extensionInstalls.consent);

  // Opens when a fresh install asks, closes when the answer is given.
  $effect(() => {
    if (target && !dialog?.open) dialog?.showModal();
    else if (!target && dialog?.open) dialog.close();
  });
</script>

<dialog
  bind:this={dialog}
  aria-label="Turn on extension"
  oncancel={(event) => {
    event.preventDefault();
    extensionInstalls.declineConsent();
  }}
>
  {#if target}
    <h2>Turn on {target.displayName}?</h2>
    <p class="mono muted">{target.id} {target.version}</p>
    <p>
      <Pill>{sourceLabel(target.source)}</Pill>
      <Pill>{target.kind}</Pill>
    </p>
    <p>It will be able to:</p>
    <ul>
      {#each permissionLines(target) as line (line)}
        <li>{line}</li>
      {/each}
    </ul>
    <p class="muted">Not now keeps it installed and off. You can turn it on from its card.</p>
    <div class="actions">
      <Button variant="ghost" onclick={() => extensionInstalls.declineConsent()}>Not now</Button>
      <Button variant="primary" onclick={() => void extensionInstalls.confirmConsent()}>Enable</Button>
    </div>
  {/if}
</dialog>

<style>
  dialog {
    width: min(26rem, 100vw - 2rem);
    margin: auto;
    padding: 1.25rem;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  p {
    margin: 0.5rem 0;
    overflow-wrap: anywhere;
  }

  ul {
    margin: 0.25rem 0 0.5rem;
    padding-left: 1.25rem;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
    margin-top: 0.875rem;
  }
</style>
