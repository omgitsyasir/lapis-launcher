<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import type { IconComponent } from '../../icon';

  type Props = HTMLButtonAttributes & {
    variant?: 'primary' | 'secondary' | 'ghost';
    size?: 'sm' | 'md';
    icon?: IconComponent;
    children?: Snippet;
  };

  let { variant = 'secondary', size = 'md', icon, children, class: extra = '', ...rest }: Props =
    $props();
</script>

<button type="button" {...rest} class={['button', variant, size, !children && 'square', extra]}>
  {#if icon}
    {@const Icon = icon}
    <Icon size="1rem" strokeWidth={1.5} aria-hidden="true" />
  {/if}
  {@render children?.()}
</button>

<style>
  .button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    flex-shrink: 0;
    min-height: 2rem;
    padding: 0 0.875rem;
    border: 1px solid transparent;
    border-radius: calc(var(--radius-base) * 0.75);
    font-weight: 500;
    white-space: nowrap;
    transition: background-color 150ms ease;
  }

  .sm {
    min-height: 1.75rem;
    padding: 0 0.625rem;
    font-size: 0.8125rem;
  }

  .square {
    aspect-ratio: 1;
    padding: 0;
  }

  .primary {
    background: var(--accent);
    color: var(--accent-fg);
  }

  .primary:hover:enabled {
    background: color-mix(in oklab, var(--accent) 88%, var(--text-primary));
  }

  .secondary {
    background: var(--bg-surface);
    border-color: var(--border-subtle);
  }

  .secondary:hover:enabled,
  .ghost:hover:enabled {
    background: var(--bg-hover);
  }

  .ghost {
    color: var(--text-secondary);
  }

  .button[aria-pressed='true'],
  .button[aria-expanded='true'] {
    background: var(--bg-active);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }
</style>
