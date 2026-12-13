<script lang="ts">
  import { extensions } from '../../stores/extensions.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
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
        : (hud.problem ?? 'The HUD is not approved yet.'),
  );

  function openExtensions(): void {
    ui.settingsOpen = false;
    ui.go({ kind: 'extensions' });
  }
</script>

<SettingsRow
  title="In-game HUD"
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
{#if reason}
  <p class="muted" role="status">
    {reason} <Button size="sm" variant="ghost" onclick={openExtensions}>Open Extensions</Button>
  </p>
{/if}
<SettingsRow
  title="Suspend and resume"
  description="Freeze a running game from its page, and let it run again. There is no global hotkey in v0.1.0: Lapis does not grab one."
>
  {#snippet control()}
    <Pill>On the game page</Pill>
  {/snippet}
</SettingsRow>
