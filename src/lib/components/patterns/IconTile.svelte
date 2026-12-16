<script lang="ts">
  import type { IconComponent } from '../../icon';

  type Props = {
    icon: IconComponent;
    tone: 'amber' | 'green' | 'blue' | 'teal' | 'violet' | 'pink';
    value: string;
    label: string;
    /** 0..1: draws a thin bar under the text. */
    progress?: number;
  };

  let { icon: Icon, tone, value, label, progress }: Props = $props();

  const pct = $derived(progress === undefined ? 0 : Math.round(Math.min(1, Math.max(0, progress)) * 100));
</script>

<div class="tile" style:--tone={`var(--tone-${tone})`}>
  <span class="square" aria-hidden="true"><Icon size="1.125rem" strokeWidth={1.75} /></span>
  <div class="text">
    <b>{value}</b>
    <span>{label}</span>
    {#if progress !== undefined}
      <div class="bar" role="progressbar" aria-label={label} aria-valuemin={0} aria-valuemax={100} aria-valuenow={pct}>
        <i style:width={`${pct}%`}></i>
      </div>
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
    height: 0.25rem;
    margin-top: 0.375rem;
    border-radius: 0.25rem;
    background: var(--border-subtle);
    overflow: hidden;
  }

  i {
    display: block;
    height: 100%;
    border-radius: 0.25rem;
    background: var(--tone);
  }
</style>
