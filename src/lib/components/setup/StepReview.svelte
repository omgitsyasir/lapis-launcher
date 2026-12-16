<script lang="ts">
  import type { Wizard } from '../../stores/wizard.svelte';

  let { wiz }: { wiz: Wizard } = $props();
</script>

<div class="change">
  <strong>Will change</strong>
  <ul>
    {#each wiz.plan.summary as line (line)}<li>{line}</li>{/each}
  </ul>
</div>
{#if wiz.mode === 'add'}
  <p class="hint"><span class="mono">{wiz.title}</span> is already in your library.</p>
{/if}

<style>
  .change {
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
  }

  .change ul {
    margin: var(--space-1) 0 0;
    padding-left: var(--space-5);
  }
</style>
