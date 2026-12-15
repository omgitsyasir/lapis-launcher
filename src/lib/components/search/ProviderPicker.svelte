<script lang="ts">
  import { providerLabel } from '../../registry-logic';
  import { providers } from '../../stores/providers.svelte';
  import { search } from '../../stores/search.svelte';
  import Button from '../ui/Button.svelte';

  function choose(namespace: string): void {
    if (namespace === providers.chosen) return;
    providers.choose(namespace);
    search.providerChanged();
  }
</script>

{#if providers.metadata.length > 1}
  <div class="picker" role="group" aria-label="Metadata provider">
    <span class="muted">Search with</span>
    {#each providers.metadata as namespace (namespace)}
      <Button
        size="sm"
        variant={namespace === providers.chosen ? 'primary' : 'secondary'}
        aria-pressed={namespace === providers.chosen}
        onclick={() => choose(namespace)}
      >
        {providerLabel(namespace)}
      </Button>
    {/each}
  </div>
{/if}

<style>
  .picker {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }
</style>
