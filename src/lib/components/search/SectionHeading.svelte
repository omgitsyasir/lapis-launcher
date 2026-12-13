<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { IconComponent } from '../../icon';

  type Props = { icon: IconComponent; title: string; trailing?: Snippet };

  let { icon: Icon, title, trailing }: Props = $props();
</script>

<div class="heading">
  <Icon size="1.125rem" strokeWidth={1.5} aria-hidden="true" />
  <h2>{title}</h2>
  {#if trailing}<span class="trailing">{@render trailing()}</span>{/if}
</div>

<style>
  .heading {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.75rem;
    color: var(--text-secondary);
  }

  h2 {
    color: var(--text-primary);
  }

  .trailing {
    margin-left: auto;
  }
</style>
