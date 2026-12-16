<script lang="ts">
  import type { ConfigPathTest } from '../../config-path-types';
  import { formatBytes } from '../../format';
  import EmptyState from '../patterns/EmptyState.svelte';

  type Props = { result: ConfigPathTest };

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
    <p>
      {result.matchedFiles.length} {result.matchedFiles.length === 1 ? 'file' : 'files'},
      {formatBytes(result.totalBytes)}
    </p>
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
