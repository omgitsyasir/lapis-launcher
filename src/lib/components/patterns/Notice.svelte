<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { EngineError } from '../../types';

  type Props = {
    tone: 'error' | 'warn' | 'info';
    /** An engine error: its message, then the code in muted mono. */
    error?: Pick<EngineError, 'message' | 'code'> | null;
    /** Draw a bordered panel. */
    boxed?: boolean;
    /** Override the announcement: `note` for static facts that are not a result of an action. */
    role?: 'alert' | 'status' | 'note';
    children?: Snippet;
  };

  let { tone, error = null, boxed = false, role, children }: Props = $props();
</script>

<p class={['notice', tone, boxed && 'boxed']} role={role ?? (tone === 'error' ? 'alert' : 'status')}>
  {@render children?.()}{#if error}{#if children}{' '}{/if}{error.message}{#if error.code}{' '}<span class="mono muted">({error.code})</span>{/if}{/if}
</p>

<style>
  .notice {
    --tone: var(--text-muted);
    color: var(--tone);
    overflow-wrap: anywhere;
  }

  .error {
    --tone: var(--status-error);
  }

  .warn {
    --tone: var(--status-warn);
  }

  .boxed {
    padding: var(--space-2) var(--space-3);
    border: 1px solid color-mix(in oklab, var(--tone) 45%, transparent);
    border-radius: calc(var(--radius-base) * 0.75);
    background: color-mix(in oklab, var(--tone) 12%, var(--bg-surface));
    font-size: var(--text-sm);
  }
</style>
