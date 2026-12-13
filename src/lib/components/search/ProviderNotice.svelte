<script lang="ts">
  import { PROVIDER_MISSING } from '../../search-types';
  import type { EngineError } from '../../types';
  import { ui } from '../../stores/ui.svelte';
  import Button from '../ui/Button.svelte';

  type Props = { error: EngineError; onretry: () => void };

  let { error, onretry }: Props = $props();
  let missing = $derived(PROVIDER_MISSING.has(error.code));
</script>

<div class="notice" role="alert">
  {#if missing}
    <p>Steam search needs the lapis-meta-steam extension. Install or enable it in Extensions.</p>
    <Button onclick={() => ui.go({ kind: 'extensions' })}>Open Extensions</Button>
  {:else}
    <p>{error.message} <span class="mono muted">{error.code}</span></p>
    <Button onclick={onretry}>Retry</Button>
  {/if}
</div>

<style>
  .notice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem 1rem;
    padding: 0.875rem 1rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
  }

  p {
    margin: 0;
  }
</style>
