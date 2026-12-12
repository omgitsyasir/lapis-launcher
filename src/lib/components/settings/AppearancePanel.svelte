<script lang="ts">
  import { ACCENT_SWATCHES, FONTS, PRESETS, type FontId } from '../../theme/presets';
  import { theme } from '../../theme/theme.svelte';
  import Button from '../ui/Button.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';

  const settings = $derived(theme.settings);
  const fontRows = [
    { key: 'fontUi', title: 'Interface font' },
    { key: 'fontHeading', title: 'Heading font' },
  ] as const;

  const isAccent = (h: number, c: number) =>
    settings.accentOverride?.h === h && settings.accentOverride.c === c;
</script>

<SettingsRow title="Theme preset">
  {#snippet control()}
    <div class="presets">
      {#each PRESETS as preset (preset.id)}
        <Button
          size="sm"
          aria-pressed={settings.preset === preset.id}
          onclick={() => (theme.settings.preset = preset.id)}
        >
          <span
            class="sample"
            data-theme={preset.id}
            style="--seed-h: {preset.seed.h}; --seed-c: {preset.seed.c}; --accent-h: {preset.accent
              .h}; --accent-c: {preset.accent.c}"
          ></span>
          {preset.name}
        </Button>
      {/each}
    </div>
  {/snippet}
</SettingsRow>

<SettingsRow title="Primary accent" description="Automatic follows the artwork, or the preset without any.">
  {#snippet control()}
    <Button
      size="sm"
      aria-pressed={settings.accentOverride === null}
      onclick={() => (theme.settings.accentOverride = null)}
    >
      Automatic
    </Button>
    {#each ACCENT_SWATCHES as swatch (swatch.name)}
      <Button
        size="sm"
        aria-label="{swatch.name} accent"
        title={swatch.name}
        aria-pressed={isAccent(swatch.h, swatch.c)}
        onclick={() => (theme.settings.accentOverride = { h: swatch.h, c: swatch.c })}
      >
        <span class="chip swatch-chip" style="--swatch-h: {swatch.h}; --swatch-c: {swatch.c}"></span>
      </Button>
    {/each}
  {/snippet}
</SettingsRow>

<SettingsRow title="Adapt colors to artwork" description="Tint the shell from the open or running game.">
  {#snippet control()}
    <Toggle
      label="Adapt colors to artwork"
      checked={settings.adaptArtwork}
      onchange={(checked) => (theme.settings.adaptArtwork = checked)}
    />
  {/snippet}
</SettingsRow>

<SettingsRow title="Roundness">
  {#snippet control()}
    <input type="range" min="0" max="16" step="1" aria-label="Roundness" bind:value={theme.settings.roundness} />
    <output class="mono">{settings.roundness}px</output>
  {/snippet}
</SettingsRow>

<SettingsRow title="Interface scale">
  {#snippet control()}
    <input type="range" min="80" max="130" step="5" aria-label="Interface scale" bind:value={theme.settings.uiScale} />
    <output class="mono">{settings.uiScale}%</output>
  {/snippet}
</SettingsRow>

{#each fontRows as row (row.key)}
  <SettingsRow title={row.title}>
    {#snippet control()}
      <select
        aria-label={row.title}
        value={settings[row.key]}
        onchange={(event) => (theme.settings[row.key] = event.currentTarget.value as FontId)}
      >
        {#each FONTS as font (font.id)}
          <option value={font.id}>{font.name}</option>
        {/each}
      </select>
    {/snippet}
  </SettingsRow>
{/each}

<div class="reset">
  <Button onclick={() => theme.reset()}>Reset appearance</Button>
</div>

<style>
  .presets {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  .sample {
    width: 1rem;
    height: 1rem;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: linear-gradient(135deg, var(--bg-canvas) 50%, var(--accent) 50%);
  }

  .chip {
    width: 1rem;
    height: 1rem;
    border-radius: 999px;
  }

  input[type='range'] {
    width: 9rem;
    max-width: 100%;
  }

  output {
    min-width: 3rem;
  }

  .reset {
    padding-top: 1rem;
  }
</style>
