<script lang="ts">
  import type { EngineError } from '../../types';
  import Notice from '../patterns/Notice.svelte';

  let { what, error }: { what: string; error: EngineError | null } = $props();
</script>

{#if error}
  <div class="wrap">
    <Notice tone="error" {error}>Could not read {what}:</Notice>
  </div>
{/if}

<style>
  .wrap {
    margin-bottom: var(--space-2);
  }
</style>
