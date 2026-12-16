<script lang="ts">
  import { presetsOf, type PresetId } from '../../../theme/presets';
  import { replayPop } from './pop';
  import { theme } from '../../../theme/theme.svelte';

  const presets = $derived(presetsOf(theme.scheme));

  function pick(id: PresetId, chip: HTMLElement): void {
    replayPop(chip);
    theme.setPreset(id);
  }
</script>

<div class="chips" role="group" aria-label="Theme">
  {#each presets as preset (preset.id)}
    <button
      type="button"
      class="chip"
      aria-pressed={theme.preset.id === preset.id}
      onclick={(event) => pick(preset.id, event.currentTarget)}
    >
      <span
        class="sample"
        data-theme={preset.id}
        style="--seed-h: {preset.seed.h}; --seed-c: {preset.seed.c}; --accent-h: {preset.accent.h}; --accent-c: {preset.accent.c}"
      ></span>
      {preset.name}
    </button>
  {/each}
</div>

<style>
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: var(--space-4);
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-height: 2rem;
    padding: 0 0.875rem 0 0.625rem;
    border: 1px solid var(--border-subtle);
    border-radius: 999px;
    background: var(--bg-surface);
    color: var(--text-secondary);
    font-weight: 500;
  }

  .chip:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .chip[aria-pressed='true'] {
    background: var(--bg-active);
    border-color: var(--accent);
    color: var(--text-primary);
  }

  .sample {
    width: 1.125rem;
    height: 1.125rem;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: linear-gradient(135deg, var(--bg-canvas) 50%, var(--accent) 50%);
  }
</style>
