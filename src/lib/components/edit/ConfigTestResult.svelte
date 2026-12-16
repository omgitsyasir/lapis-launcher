<script lang="ts">
  import type { ConfigPathTest } from '../../config-path-types';
  import { formatBytes } from '../../format';

  type Props = { result: ConfigPathTest };

  let { result }: Props = $props();
</script>

<div class="result" role="status">
  {#if result.matchedFiles.length === 0}
    <p class="muted">No files match yet.</p>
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
    gap: 0.25rem;
    overflow-wrap: anywhere;
  }

  ul {
    display: grid;
    gap: 0.125rem;
    font-size: 0.8125rem;
  }
</style>
