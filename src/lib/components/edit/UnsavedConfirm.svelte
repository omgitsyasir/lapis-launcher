<script lang="ts">
  import Button from '../ui/Button.svelte';

  type Props = { onkeep: () => void; ondiscard: () => void };

  let { onkeep, ondiscard }: Props = $props();
  let box = $state<HTMLElement>();

  // Keyboard users land on the safe choice.
  $effect(() => box?.querySelector<HTMLElement>('button')?.focus());
</script>

<div class="scrim">
  <div class="box" role="alertdialog" aria-labelledby="unsaved-title" bind:this={box}>
    <h3 id="unsaved-title">Discard unsaved changes?</h3>
    <p class="muted">What you changed in this window has not been saved.</p>
    <div class="actions">
      <Button onclick={onkeep}>Keep editing</Button>
      <Button variant="primary" onclick={ondiscard}>Discard</Button>
    </div>
  </div>
</div>

<style>
  .scrim {
    position: absolute;
    inset: 0;
    z-index: 1;
    display: grid;
    place-items: center;
    background: var(--scrim);
  }

  .box {
    display: grid;
    gap: 0.625rem;
    width: min(24rem, 90%);
    padding: 1.25rem;
    background: var(--bg-elevated);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
  }
</style>
