<script lang="ts">
  import { toasts } from '../../stores/toasts.svelte';
  import Button from '../ui/Button.svelte';
</script>

<div class="host" role="status" aria-live="polite">
  {#each toasts.items as toast (toast.id)}
    <div class="toast {toast.tone}">
      <button type="button" class="text" onclick={() => toasts.dismiss(toast.id)}>{toast.text}</button>
      {#if toast.action}
        {@const action = toast.action}
        <Button
          size="sm"
          onclick={() => {
            toasts.dismiss(toast.id);
            action.run();
          }}
        >
          {action.label}
        </Button>
      {/if}
    </div>
  {/each}
</div>

<style>
  .host {
    position: fixed;
    right: 1rem;
    bottom: 1rem;
    z-index: 100;
    display: grid;
    gap: 0.5rem;
    width: min(22rem, 100vw - 2rem);
    pointer-events: none;
  }

  .toast {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    pointer-events: auto;
    padding: 0.625rem 0.875rem;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-strong);
    border-left: 3px solid var(--accent);
    border-radius: var(--radius-base);
    box-shadow: 0 0.5rem 1.5rem var(--shadow-color);
  }

  .text {
    flex: 1;
    min-width: 0;
    text-align: left;
    overflow-wrap: anywhere;
  }

  .warn {
    border-left-color: var(--status-warn);
  }

  .error {
    border-left-color: var(--status-error);
  }
</style>
