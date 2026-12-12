<script lang="ts">
  import { library } from '../../stores/library.svelte';
</script>

<ul class="mono">
  {#each library.logs as line (line.id)}
    <li class={line.level}>
      <span class="muted">{line.at} {line.source}</span>
      {#if line.level !== 'info'}<strong>{line.level}</strong>{/if}
      <p>{line.message}</p>
    </li>
  {:else}
    <li class="muted">No log lines.</li>
  {/each}
</ul>

<style>
  ul {
    font-size: 0.75rem;
  }

  li {
    padding: 0.375rem 0 0.375rem 0.5rem;
    border-bottom: 1px solid var(--border-subtle);
    border-left: 2px solid transparent;
    overflow-wrap: anywhere;
  }

  .warn {
    border-left-color: var(--status-warn);
  }

  .error {
    border-left-color: var(--status-error);
  }
</style>
