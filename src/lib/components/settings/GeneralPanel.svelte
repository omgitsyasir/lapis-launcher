<script lang="ts">
  import { prefs } from '../../stores/prefs.svelte';
  import { drawerFitsWindow } from '../../stores/ui.svelte';
  import type { Section } from '../../stores/ui.svelte';
  import House from 'lucide-svelte/icons/house';
  import PanelRight from 'lucide-svelte/icons/panel-right';
  import EyeOff from 'lucide-svelte/icons/eye-off';
  import Film from 'lucide-svelte/icons/film';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';

  const START_PAGES: { id: Section; name: string }[] = [
    { id: 'all', name: 'Library' },
    { id: 'recent', name: 'Recent' },
    { id: 'installed', name: 'Installed' },
  ];
</script>

<SettingsSection title="Startup">
  <SettingsRow title="Start page" icon={House} description="The view Lapis opens on.">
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

  <SettingsRow title="Open activity drawer at startup" icon={PanelRight} description="Show downloads and activity beside the library when Lapis starts.">
    {#snippet control()}
      <Toggle
        label="Open activity drawer at startup"
        checked={prefs.values.drawerOnStartup ?? drawerFitsWindow()}
        onchange={(checked) => prefs.set('drawerOnStartup', checked)}
      />
    {/snippet}
  </SettingsRow>
</SettingsSection>

<SettingsSection title="Content">
  <SettingsRow title="Show hidden achievements" icon={EyeOff} description="Reveal the names of achievements that are still locked.">
    {#snippet control()}
      <Toggle
        label="Show hidden achievements"
        checked={prefs.values.showHiddenAchievements}
        onchange={(checked) => prefs.set('showHiddenAchievements', checked)}
      />
    {/snippet}
  </SettingsRow>

  <SettingsRow title="Allow online trailers" icon={Film} description="Trailers stream from the store only when you click them.">
    {#snippet control()}
      <Toggle
        label="Allow online trailers"
        checked={prefs.values.onlineTrailers}
        onchange={(checked) => prefs.set('onlineTrailers', checked)}
      />
    {/snippet}
  </SettingsRow>
</SettingsSection>
