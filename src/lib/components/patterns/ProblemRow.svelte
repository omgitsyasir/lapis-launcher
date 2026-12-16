<script lang="ts">
  import TriangleAlert from 'lucide-svelte/icons/triangle-alert';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';

  type Props = {
    /** One friendly sentence. Never put a code in it. */
    message: string;
    /** Engine detail, shown only behind "Details". */
    code?: Pick<EngineError, 'code'>['code'];
    detail?: string;
    /** Fix button label, e.g. "Update". */
    fixLabel?: string;
    onfix?: () => void;
  };

  let { message, code, detail, fixLabel, onfix }: Props = $props();
</script>

<div class="problem" role="status">
  <span class="square" aria-hidden="true"><TriangleAlert size="1.125rem" strokeWidth={1.75} /></span>
  <div class="text">
    <p>{message}</p>
    {#if code || detail}
      <details>
        <summary>Details</summary>
        {#if detail}<p class="hint">{detail}</p>{/if}
        {#if code}<code class="mono">{code}</code>{/if}
      </details>
    {/if}
  </div>
  {#if fixLabel && onfix}
    <Button size="sm" onclick={onfix}>{fixLabel}</Button>
  {/if}
</div>

<style>
  .problem {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-3) 0.875rem;
    border: 1px solid color-mix(in oklab, var(--status-warn) 32%, transparent);
    border-radius: var(--radius-base);
    background: color-mix(in oklab, var(--status-warn) 9%, transparent);
    font-size: var(--text-sm);
  }

  .square {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 2rem;
    height: 2rem;
    border-radius: calc(var(--radius-base) * 1.1);
    background: color-mix(in oklab, var(--status-warn) 18%, transparent);
    color: var(--status-warn);
  }

  .text {
    flex: 1;
    min-width: 0;
  }

  p {
    margin: 0;
    color: var(--text-secondary);
  }

  details {
    margin-top: var(--space-1);
    font-size: var(--text-xs);
    color: var(--text-muted);
  }

  summary {
    cursor: pointer;
  }

  code {
    display: block;
    margin-top: var(--space-1);
    overflow-wrap: anywhere;
  }
</style>
