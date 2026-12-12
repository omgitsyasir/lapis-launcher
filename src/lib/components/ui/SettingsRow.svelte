<script lang="ts">
  import type { Snippet } from 'svelte';

  type Props = { title: string; description?: string; control: Snippet };

  let { title, description, control }: Props = $props();
</script>

<div class="row">
  <div class="text">
    <h3>{title}</h3>
    {#if description}
      <p class="muted">{description}</p>
    {/if}
  </div>
  <div class="control">{@render control()}</div>
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.625rem 1rem;
    padding: 0.875rem 0;
    border-bottom: 1px solid var(--border-subtle);
  }

  .text {
    flex: 1 1 10rem;
  }

  p {
    font-size: 0.8125rem;
  }

  .control {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    max-width: 100%;
  }
</style>
