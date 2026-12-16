<script lang="ts">
  import type { AchievementSourceTest } from '../../achievement-types';

  type Props = { result: AchievementSourceTest };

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
    <p>{result.parsed} achievements, {result.unlocked} unlocked</p>
  {/if}
  {#if result.error}
    <p class="error">{result.error.message} ({result.error.code})</p>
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

  .error {
    color: var(--status-error);
  }
</style>
