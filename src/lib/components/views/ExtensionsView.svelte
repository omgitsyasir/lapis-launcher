<script lang="ts">
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import { splitBySource } from '../../extension-sections';
  import { extensionInstalls } from '../../stores/extension-installs.svelte';
  import { extensions } from '../../stores/extensions.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import AddExtensionSource from './AddExtensionSource.svelte';
  import BundledNotice from './BundledNotice.svelte';
  import ExtensionConsentDialog from './ExtensionConsentDialog.svelte';
  import ExtensionSection from './ExtensionSection.svelte';

  // Errors of packages that never became an extension have no row of their own.
  let loose = $derived.by(() => {
    const listed = new Set(extensions.overview.extensions.map((item) => item.id.toLowerCase()));
    return extensions.overview.errors.filter(
      (error) => !listed.has(error.extensionId?.toLowerCase() ?? ''),
    );
  });
  let none = $derived(extensions.overview.extensions.length === 0);
  let sections = $derived(splitBySource(extensions.overview.extensions));
</script>

<div class="head">
  <h1>Extensions</h1>
  <div class="buttons">
    <Button
      icon={RefreshCw}
      disabled={extensionInstalls.checking || none}
      onclick={() => void extensionInstalls.checkUpdates()}
    >
      {extensionInstalls.checking ? 'Checking…' : 'Check for updates'}
    </Button>
    <Button icon={RefreshCw} disabled={extensions.busy} onclick={() => void extensions.rescan()}>
      Rescan
    </Button>
  </div>
</div>
{#if extensions.error}
  <p role="alert">{extensions.error.message} <span class="mono muted">{extensions.error.code}</span></p>
{/if}
<div class="stack">
  <BundledNotice />
  <ExtensionSection
    heading="Official (bundled)"
    items={sections.official}
    empty="No official extensions are installed. They come with the installer."
  />
  <ExtensionSection
    heading="Added"
    items={sections.added}
    empty="Nothing added yet. Use Add an extension below."
  />
  {#if loose.length}
    <Card>
      <h2>Could not load</h2>
      {#each loose as error (error.folder)}
        <p class="mono muted">{error.folder}</p>
        <p>{error.message}</p>
      {/each}
    </Card>
  {/if}
  <AddExtensionSource />
</div>
<ExtensionConsentDialog />

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    margin-bottom: 1rem;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  .stack {
    display: grid;
    gap: 1rem;
  }

  p {
    margin: 0.375rem 0;
    overflow-wrap: anywhere;
  }
</style>
