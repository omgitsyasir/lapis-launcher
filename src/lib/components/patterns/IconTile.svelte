<script lang="ts">
  import type { IconComponent } from '../../icon';
  import ProgressBar from './ProgressBar.svelte';

  type Props = {
    icon: IconComponent;
    tone: 'amber' | 'green' | 'blue' | 'teal' | 'violet' | 'pink';
    value: string;
    label: string;
    /** 0..1: draws a thin bar under the text. */
    progress?: number;
    /** Lets the bar fill from zero the first time it appears (see ProgressBar). */
    fillKey?: string;
    /** No box of its own: for a parent that draws the box. */
    bare?: boolean;
  };

  let { icon: Icon, tone, value, label, progress, fillKey, bare = false }: Props = $props();
</script>

<div class="tile" class:bare style:--tone={`var(--tone-${tone})`}>
  <span class="square" aria-hidden="true"><Icon size="1.125rem" strokeWidth={1.75} /></span>
  <div class="text">
    <b>{value}</b>
    <span>{label}</span>
    {#if progress !== undefined}
      <div class="bar"><ProgressBar value={progress} {label} {fillKey} /></div>
    {/if}
  </div>
</div>

<style>
  .tile {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: 0.6875rem var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-elevated);
  }

  .tile.bare {
    padding: 0;
    border: 0;
    background: none;
  }

  .square {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 2.125rem;
    height: 2.125rem;
    border-radius: calc(var(--radius-base) * 1.1);
    background: color-mix(in oklab, var(--tone) 16%, transparent);
    color: var(--tone);
  }

  .text {
    flex: 1;
    min-width: 0;
  }

  b {
    display: block;
    font-size: var(--text-sm);
    font-weight: 650;
  }

  span:not(.square) {
    font-size: var(--text-xs);
    color: var(--text-muted);
  }

  .bar {
    margin-top: 0.375rem;
  }
</style>
