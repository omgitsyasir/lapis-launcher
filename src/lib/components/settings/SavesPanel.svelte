<script lang="ts">
  import { onMount } from 'svelte';
  import { api, toEngineError } from '../../api';
  import type { EmulatorSaves } from '../../install-types';
  import type { EngineError } from '../../types';
  import Notice from '../patterns/Notice.svelte';
  import FolderTree from 'lucide-svelte/icons/folder-tree';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';

  const MODES: { id: EmulatorSaves; name: string }[] = [
    { id: 'perGame', name: 'A folder per game' },
    { id: 'shared', name: "The emulator's shared folder" },
  ];

  let mode = $state<EmulatorSaves>('perGame');
  let loading = $state(true);
  let loaded = $state(false);
  let error = $state<EngineError | null>(null);

  onMount(async () => {
    try {
      mode = await api.emulatorSavesMode();
      loaded = true;
    } catch (caught) {
      error = toEngineError(caught);
    } finally {
      loading = false;
    }
  });

  async function change(next: EmulatorSaves): Promise<void> {
    const before = mode;
    error = null;
    mode = next;
    try {
      await api.setEmulatorSavesMode(next);
    } catch (caught) {
      mode = before;
      error = toEngineError(caught);
    }
  }
</script>

<SettingsSection title="Emulated games">
  <SettingsRow
    title="Emulated game saves"
    icon={FolderTree}
    description="Where an emulated game keeps its saves. It takes effect at the next launch."
  >
    {#snippet control()}
      <select
        aria-label="Emulated game saves"
        value={mode}
        disabled={loading || !loaded}
        onchange={(event) => void change(event.currentTarget.value as EmulatorSaves)}
      >
        {#each MODES as option (option.id)}
          <option value={option.id}>{option.name}</option>
        {/each}
      </select>
    {/snippet}
  </SettingsRow>
</SettingsSection>
{#if error}
  <Notice tone="error" {error} />
{/if}
