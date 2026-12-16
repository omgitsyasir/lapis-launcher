<script lang="ts">
  import Button from '../ui/Button.svelte';

  type Props = {
    dirty: boolean;
    busy?: boolean;
    /** Save cannot run now (the message says why). */
    saveDisabled?: boolean;
    message?: string;
    onsave: () => void;
    ondiscard: () => void;
  };

  let {
    dirty,
    busy = false,
    saveDisabled = false,
    message = 'You have unsaved changes',
    onsave,
    ondiscard,
  }: Props = $props();
</script>

<!-- Place inside a positioned container; Escape is deliberately not handled, so it never discards. -->
<!-- Announced when the bar appears; the bar itself is inert while hidden. -->
<span class="sr-only" role="status">{dirty ? message : ''}</span>
<div class={['bar', dirty && 'show']} role="region" aria-label="Unsaved changes" inert={!dirty}>
  <span class="msg">{message}</span>
  <Button variant="ghost" disabled={busy} onclick={ondiscard}>Discard</Button>
  <Button variant="primary" disabled={busy || saveDisabled} aria-busy={busy} onclick={onsave}>
    {busy ? 'Saving…' : 'Save'}
  </Button>
</div>

<style>
  .bar {
    position: absolute;
    left: 50%;
    bottom: var(--space-5);
    z-index: 5;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-5);
    border: 1px solid var(--border-strong);
    border-radius: calc(var(--radius-base) * 1.6);
    background: var(--bg-elevated);
    box-shadow: 0 0.875rem 2.5rem var(--shadow-color);
    opacity: 0;
    visibility: hidden;
    pointer-events: none;
    transform: translate(-50%, 160%);
    /* Hide only after the slide-down finishes; show at once. */
    transition:
      transform var(--motion-slow) var(--ease-spring),
      opacity var(--motion-base) var(--ease-standard),
      visibility 0s linear var(--motion-slow);
  }

  .show {
    opacity: 1;
    visibility: visible;
    pointer-events: auto;
    transform: translate(-50%, 0);
    transition:
      transform var(--motion-slow) var(--ease-spring),
      opacity var(--motion-base) var(--ease-standard),
      visibility 0s;
  }

  .msg {
    font-size: var(--text-sm);
    font-weight: 500;
  }
</style>
