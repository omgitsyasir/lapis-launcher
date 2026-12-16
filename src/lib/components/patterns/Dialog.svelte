<script lang="ts">
  import type { Snippet } from 'svelte';

  type Props = {
    /** Width step: sm 26rem, md 34rem, lg 42rem. */
    size?: 'sm' | 'md' | 'lg';
    title: string;
    /** One line of context under the title. */
    lede?: string;
    /** Accessible name; defaults to the title. */
    label?: string;
    role?: 'dialog' | 'alertdialog';
    onclose?: () => void;
    oncancel?: (event: Event) => void;
    children?: Snippet;
    /** Buttons: Cancel (ghost) first, secondary actions next, the one primary last. */
    footer?: Snippet;
  };

  let { size = 'md', title, lede, label, role, onclose, oncancel, children, footer }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let opener: HTMLElement | null = null;

  export function show(): void {
    if (dialog?.open) return;
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    dialog?.showModal();
  }

  export function close(): void {
    dialog?.close();
  }
</script>

<dialog
  bind:this={dialog}
  class={size}
  {role}
  aria-label={label ?? title}
  {oncancel}
  onclose={() => {
    opener?.focus();
    onclose?.();
  }}
>
  <h2>{title}</h2>
  {#if lede}<p class="hint">{lede}</p>{/if}
  <div class="body">{@render children?.()}</div>
  {#if footer}<footer class="actions">{@render footer()}</footer>{/if}
</dialog>

<style>
  dialog {
    width: min(var(--size), 92vw);
    max-height: 85vh;
    margin: auto;
    padding: var(--space-5);
    overflow-y: auto;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog.sm {
    --size: 26rem;
  }

  dialog.md {
    --size: 34rem;
  }

  dialog.lg {
    --size: 42rem;
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  .hint {
    margin-top: var(--space-1);
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    margin-top: var(--space-3);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
    margin-top: var(--space-4);
  }
</style>
