<script lang="ts">
  import { entryCategories, type Coverage } from '../../snapshot-coverage';
  import type { SaveLineageEntry } from '../../types';
  import Pill from '../ui/Pill.svelte';

  type Props = { entry: Pick<SaveLineageEntry, 'categories'>; fallback: Coverage[] };

  let { entry, fallback }: Props = $props();
  let shown = $derived(entryCategories(entry, fallback));
</script>

<div class="categories">
  {#each shown.items as item (item.kind)}
    <Pill tone="neutral">{item.label}</Pill>
  {/each}
  {#if shown.inferred}
    <span class="hint">from current rules</span>
  {/if}
</div>

<style>
  .categories {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
