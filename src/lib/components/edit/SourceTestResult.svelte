<script lang="ts">
  import type { AchievementSourceTest } from '../../achievement-types';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';

  type Props = { result: AchievementSourceTest };

  let { result }: Props = $props();
</script>

<div class="result" role="status">
  {#if result.matchedFiles.length === 0}
    <EmptyState text="No files match yet." />
  {:else}
    <ul class="mono">
      {#each result.matchedFiles as file (file)}
        <li>{file}</li>
      {/each}
    </ul>
    <p>{result.parsed} achievements, {result.unlocked} unlocked</p>
  {/if}
  {#if result.error}
    <Notice tone="error" error={result.error} />
  {/if}
</div>

<style>
  .result {
    display: grid;
    gap: var(--space-1);
    overflow-wrap: anywhere;
  }

  ul {
    display: grid;
    gap: 0.125rem;
    font-size: var(--text-sm);
  }
</style>
