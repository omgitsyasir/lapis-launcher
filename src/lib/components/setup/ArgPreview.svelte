<script lang="ts">
  import { parseArgs } from '../../launch-args';

  let { text }: { text: string } = $props();

  let parsed = $derived(parseArgs(text));
</script>

{#if parsed.length}
  <ul class="chips mono" aria-label="Parsed arguments">
    {#each parsed as arg, i (i)}
      <li>{arg === '' ? '""' : arg}</li>
    {/each}
  </ul>
{/if}

<style>
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    list-style: none;
    padding: 0;
    font-size: var(--text-xs);
  }

  li {
    padding: 0.0625rem 0.375rem;
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.5);
    background: var(--bg-surface);
    overflow-wrap: anywhere;
  }
</style>
