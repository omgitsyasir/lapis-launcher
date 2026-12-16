<script lang="ts">
  import { extensions } from '../../stores/extensions.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Pill from '../ui/Pill.svelte';
  import MonitorPlay from 'lucide-svelte/icons/monitor-play';
  import Pause from 'lucide-svelte/icons/pause';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';

  let hud = $derived(
    extensions.overview.extensions.find(
      (item) => item.kind === 'Companion' && item.provides.includes('companion:hud'),
    ),
  );
  let usable = $derived(hud !== undefined && extensions.canEnable(hud));
  let reason = $derived(
    !hud
      ? 'The HUD is not installed.'
      : usable
        ? ''
        : (hud.problem ?? 'The HUD is not enabled yet.'),
  );

  function openExtensions(): void {
    ui.settingsOpen = false;
    ui.go({ kind: 'extensions' });
  }
</script>

<SettingsSection title="Overlay">
  <SettingsRow
    title="In-game HUD"
    icon={MonitorPlay}
    description="An overlay shown over the game while it runs. Lapis starts it after the game and stops it a few seconds after the game exits. The switch applies to all games."
  >
    {#snippet control()}
      {#if hud}
        <Pill tone={hud.enabled ? 'installed' : 'neutral'}>{hud.enabled ? 'On' : 'Off'}</Pill>
      {/if}
      {#if hud && usable}
        <Toggle
          label="In-game HUD"
          checked={hud.enabled}
          onchange={(checked) => void extensions.setEnabled(hud.id, checked)}
        />
      {:else}
        <Pill tone="warn">Unavailable</Pill>
      {/if}
    {/snippet}
  </SettingsRow>
</SettingsSection>
{#if reason}
  <div class="problem">
    <ProblemRow message={reason} fixLabel="Open Extensions" onfix={openExtensions} />
  </div>
{/if}
<SettingsSection title="While a game runs">
  <SettingsRow
    title="Suspend and resume"
    icon={Pause}
    description="Freeze a running game from its page, and let it run again. There is no global hotkey: Lapis does not grab one."
  >
    {#snippet control()}
      <Pill>On the game page</Pill>
    {/snippet}
  </SettingsRow>
</SettingsSection>

<style>
  .problem {
    margin-bottom: var(--space-5);
  }
</style>
