<script lang="ts">
  import type { Snippet } from 'svelte';

  type Props = {
    title: string;
    description: string;
    /** Token name for the dot, e.g. `--tone-blue`. */
    color: string;
    size: string;
    control?: Snippet;
  };

  let { title, description, color, size, control }: Props = $props();
</script>

<div class="row">
  <span class="dot" style:background="var({color})" aria-hidden="true"></span>
  <div class="text">
    <h4>{title}</h4>
    <p class="muted">{description}</p>
  </div>
  <span class="size mono">{size}</span>
  <div class="action">{@render control?.()}</div>
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.625rem 0.875rem;
    padding: 0.875rem var(--space-4);
  }

  .row:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }

  .dot {
    flex-shrink: 0;
    width: 0.625rem;
    height: 0.625rem;
    border-radius: 50%;
  }

  .text {
    flex: 1 1 10rem;
    min-width: 0;
  }

  h4 {
    font-weight: 600;
  }

  p {
    font-size: 0.8125rem;
  }

  .size {
    min-width: 5rem;
    white-space: nowrap;
    text-align: right;
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }

  .action {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    min-width: 8rem;
  }
</style>
