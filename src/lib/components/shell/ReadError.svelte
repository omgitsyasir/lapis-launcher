<script lang="ts">
  import type { EngineError } from '../../types';

  let { what, error }: { what: string; error: EngineError | null } = $props();
</script>

{#if error}
  <p role="alert">
    Could not read {what}: {error.message} <span class="mono muted">{error.code}</span>
  </p>
{/if}

<style>
  p {
    margin-bottom: 0.5rem;
    overflow-wrap: anywhere;
  }
</style>
