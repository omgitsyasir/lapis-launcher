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
  <p class="muted"><span class="mono">{wiz.title}</span> is already in your library.</p>
{/if}

<style>
  .change {
    padding: 0.625rem 0.75rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
  }

  .change ul {
    margin: 0.25rem 0 0;
    padding-left: 1.25rem;
  }
</style>
