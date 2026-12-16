<script lang="ts">
  import { extensionConfig } from '../../stores/extension-config.svelte';
  import { extensions } from '../../stores/extensions.svelte';
  import { providers } from '../../stores/providers.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import SettingsSection from '../patterns/SettingsSection.svelte';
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
  <SettingsSection title={nameOf(id)} description="Settings this metadata provider asks for.">
    <div class="form"><ExtensionConfigForm {id} /></div>
  </SettingsSection>
{:else}
  <EmptyState text="No provider has settings." />
{/each}

<style>
  .form {
    padding: var(--space-3) var(--space-4);
  }
</style>
