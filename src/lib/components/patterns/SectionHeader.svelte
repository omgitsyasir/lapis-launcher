<script lang="ts">
  import type { Snippet } from 'svelte';

  type Props = {
    title: string;
    description?: string;
    level?: 2 | 3;
    actions?: Snippet;
  };

  let { title, description, level = 2, actions }: Props = $props();
</script>

<div class="head">
  <div class="text">
    <svelte:element this={level === 2 ? 'h2' : 'h3'}>{title}</svelte:element>
    {#if description}<p class="hint">{description}</p>{/if}
  </div>
  {#if actions}<div class="actions">{@render actions()}</div>{/if}
</div>

<style>
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .actions {
    display: flex;
    gap: var(--space-2);
  }
</style>
