<script lang="ts">
  import Download from 'lucide-svelte/icons/download';
  import { OFFICIAL_CATALOG } from '../../extension-catalog';
  import { extensionInstalls } from '../../stores/extension-installs.svelte';
  import { extensions } from '../../stores/extensions.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';

  let { heading = 'Official extensions' }: { heading?: string } = $props();

  const installed = (id: string) => extensions.overview.extensions.some((item) => item.id === id);
</script>

<section aria-label={heading}>
  <h2>{heading}</h2>
  <ul>
    {#each OFFICIAL_CATALOG as entry (entry.id)}
      {@const installing = extensionInstalls.isPending(extensionInstalls.catalogKey(entry))}
      <Card as="li">
        <h3>{entry.displayName}</h3>
        <p class="mono muted">{entry.id}</p>
        <p>{entry.description}</p>
        {#if installed(entry.id)}
          <Pill tone="installed">Installed</Pill>
        {:else}
          <Button
            size="sm"
            icon={Download}
            disabled={installing}
            onclick={() => void extensionInstalls.installCatalog(entry)}
          >
            {installing ? 'Installing…' : 'Install'}
          </Button>
        {/if}
      </Card>
    {/each}
  </ul>
</section>

<style>
  h2 {
    margin-bottom: 0.625rem;
  }

  h3 {
    font-size: 0.9375rem;
  }

  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(16rem, 100%), 1fr));
    gap: 0.75rem;
  }

  p {
    margin: 0.375rem 0;
    overflow-wrap: anywhere;
  }
</style>
