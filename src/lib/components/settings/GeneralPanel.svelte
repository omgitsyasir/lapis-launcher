<script lang="ts">
  import { prefs } from '../../stores/prefs.svelte';
  import { drawerFitsWindow } from '../../stores/ui.svelte';
  import type { Section } from '../../stores/ui.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';

  const START_PAGES: { id: Section; name: string }[] = [
    { id: 'all', name: 'All Games' },
    { id: 'recent', name: 'Recent' },
    { id: 'installed', name: 'Installed' },
  ];
</script>

<SettingsRow title="Start page" description="The view Lapis opens on.">
  {#snippet control()}
    <select
      aria-label="Start page"
      value={prefs.values.startPage}
      onchange={(event) => prefs.set('startPage', event.currentTarget.value as Section)}
    >
      {#each START_PAGES as page (page.id)}
        <option value={page.id}>{page.name}</option>
      {/each}
    </select>
  {/snippet}
</SettingsRow>

<SettingsRow title="Open activity drawer at startup">
  {#snippet control()}
    <Toggle
      label="Open activity drawer at startup"
      checked={prefs.values.drawerOnStartup ?? drawerFitsWindow()}
      onchange={(checked) => prefs.set('drawerOnStartup', checked)}
    />
  {/snippet}
</SettingsRow>

<SettingsRow title="Show hidden achievements" description="Reveal locked hidden achievements.">
  {#snippet control()}
    <Toggle
      label="Show hidden achievements"
      checked={prefs.values.showHiddenAchievements}
      onchange={(checked) => prefs.set('showHiddenAchievements', checked)}
    />
  {/snippet}
</SettingsRow>

<SettingsRow title="Allow online trailers" description="Trailers stream from the store when clicked.">
  {#snippet control()}
    <Toggle
      label="Allow online trailers"
      checked={prefs.values.onlineTrailers}
      onchange={(checked) => prefs.set('onlineTrailers', checked)}
    />
  {/snippet}
</SettingsRow>
