<script lang="ts">
  import type { InstalledExtension } from '../../types';
  import ExtensionCard from './ExtensionCard.svelte';

  let { heading, items, empty }: { heading: string; items: InstalledExtension[]; empty: string } =
    $props();
</script>

<section aria-label={heading}>
  <h2>{heading}</h2>
  {#if items.length}
    <ul>
      {#each items as extension (extension.id)}
        <ExtensionCard {extension} />
      {/each}
    </ul>
  {:else}
    <p class="muted">{empty}</p>
  {/if}
</section>

<style>
  h2 {
    margin-bottom: 0.625rem;
  }

  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(16rem, 100%), 1fr));
    gap: 0.75rem;
  }
</style>
