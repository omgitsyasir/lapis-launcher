<script lang="ts">
  import { extensionConfig } from '../../stores/extension-config.svelte';
  import { extensions } from '../../stores/extensions.svelte';
  import { providers } from '../../stores/providers.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import ExtensionConfigForm from '../views/ExtensionConfigForm.svelte';

  // The metadata providers the registry lists, once each.
  let ids = $derived([...new Set((providers.registry?.metadata ?? []).map((cap) => cap.extensionId))]);
  let withSettings = $derived(ids.filter((id) => extensionConfig.hasSettings(id)));

  $effect(() => {
    for (const id of ids) {
      if (!extensionConfig.has(id)) void extensionConfig.load(id);
    }
  });

  const nameOf = (id: string) =>
    extensions.overview.extensions.find((item) => item.id === id)?.displayName ?? id;
</script>

{#each withSettings as id (id)}
  <section>
    <SectionHeader level={3} title={nameOf(id)} />
    <ExtensionConfigForm {id} />
  </section>
{:else}
  <EmptyState text="No provider has settings." />
{/each}

<style>
  section + section {
    margin-top: var(--space-5);
  }
</style>
