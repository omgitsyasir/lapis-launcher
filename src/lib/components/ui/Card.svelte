<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';

  type Props = HTMLAttributes<HTMLElement> & {
    as?: 'div' | 'span' | 'article' | 'li';
    padded?: boolean;
    children: Snippet;
  };

  let { as = 'div', padded = true, children, class: extra = '', ...rest }: Props = $props();
</script>

<svelte:element this={as} {...rest} class={['card', padded && 'padded', extra]}>
  {@render children()}
</svelte:element>

<style>
  .card {
    display: block;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    overflow: hidden;
  }

  .padded {
    padding: 0.875rem;
  }
</style>
