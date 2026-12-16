<script lang="ts">
  import Cloud from 'lucide-svelte/icons/cloud';
  import Heading from 'lucide-svelte/icons/heading';
  import Image from 'lucide-svelte/icons/image';
  import Palette from 'lucide-svelte/icons/palette';
  import Scaling from 'lucide-svelte/icons/scaling';
  import SquareRoundCorner from 'lucide-svelte/icons/square-round-corner';
  import SunMoon from 'lucide-svelte/icons/sun-moon';
  import Type from 'lucide-svelte/icons/type';
  import { theme } from '../../theme/theme.svelte';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import Pill from '../ui/Pill.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import AccentSwatches from './appearance/AccentSwatches.svelte';
  import FontRow from './appearance/FontRow.svelte';
  import SchemeSwitch from './appearance/SchemeSwitch.svelte';
  import SliderRow from './appearance/SliderRow.svelte';
  import ThemeChips from './appearance/ThemeChips.svelte';

  const settings = $derived(theme.settings);
</script>

<SettingsSection title="Theme">
  <ThemeChips />
  <SettingsRow title="Light or dark" icon={SunMoon} description="System follows your computer and switches with it.">
    {#snippet control()}<SchemeSwitch />{/snippet}
  </SettingsRow>
  <SettingsRow title="Match my other devices" icon={Cloud} description="Use the same look on every device you sync with.">
    {#snippet control()}
      {#if theme.syncNote === 'needs-core'}
        <span class="hint">Needs sync</span>
      {:else if theme.syncNote === 'too-large'}
        <span class="hint">Too much to sync</span>
      {:else if theme.syncNote === 'failed'}
        <span class="hint">Could not sync</span>
      {/if}
      <Toggle
        label="Match my other devices"
        checked={settings.appearanceSync}
        onchange={(on) => void theme.setSync(on)}
      />
    {/snippet}
  </SettingsRow>
</SettingsSection>

<SettingsSection title="Colours">
  <SettingsRow title="Accent" icon={Palette} description="Buttons, progress bars and anything selected.">
    {#snippet control()}<AccentSwatches />{/snippet}
  </SettingsRow>
  <SettingsRow
    title="Adapt colours to artwork"
    icon={Image}
    description="Recolour the window from the open game's art: accent, background and glow."
  >
    {#snippet control()}
      <Pill tone="accent">BETA</Pill>
      <Toggle
        label="Adapt colours to artwork"
        checked={settings.adaptArtwork}
        onchange={(checked) => (theme.settings.adaptArtwork = checked)}
      />
    {/snippet}
  </SettingsRow>
</SettingsSection>

<SettingsSection title="Interface">
  <SliderRow
    title="Roundness"
    icon={SquareRoundCorner}
    description="How rounded cards, buttons and covers are."
    min={0}
    max={16}
    step={1}
    unit="px"
    value={settings.roundness}
    onchange={(value) => (theme.settings.roundness = value)}
  />
  <SliderRow
    title="Interface scale"
    icon={Scaling}
    description="Make everything bigger or smaller."
    min={80}
    max={130}
    step={5}
    unit="%"
    value={settings.uiScale}
    onchange={(value) => (theme.settings.uiScale = value)}
  />
  <FontRow
    title="Interface font"
    icon={Type}
    description="The font for text, buttons and menus."
    value={settings.fontUi}
    onchange={(value) => (theme.settings.fontUi = value)}
  />
  <FontRow
    title="Heading font"
    icon={Heading}
    description="The font for titles and section names."
    value={settings.fontHeading}
    onchange={(value) => (theme.settings.fontHeading = value)}
  />
</SettingsSection>
