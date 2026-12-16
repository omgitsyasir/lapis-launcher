<script lang="ts">
  import { extensionConfig } from '../../stores/extension-config.svelte';
  import { extensions } from '../../stores/extensions.svelte';
  import { providers } from '../../stores/providers.svelte';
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
    <h3>{nameOf(id)}</h3>
    <ExtensionConfigForm {id} />
  </section>
{:else}
  <p class="muted">No provider has settings.</p>
{/each}

<style>
  section + section {
    margin-top: 1.25rem;
  }

  h3 {
    margin-bottom: 0.25rem;
    font-size: 0.9375rem;
  }
</style>
