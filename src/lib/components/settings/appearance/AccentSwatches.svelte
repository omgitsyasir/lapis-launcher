<script lang="ts">
  import { ACCENT_SWATCHES } from '../../../theme/presets';
  import { theme } from '../../../theme/theme.svelte';

  /** Which swatch just got picked: `auto` or a swatch name. Only that one plays the pop. */
  let popped = $state<string | null>(null);

  const isAccent = (h: number, c: number) =>
    theme.settings.accentOverride?.h === h && theme.settings.accentOverride.c === c;

  function pick(key: string, accent: { h: number; c: number } | null): void {
    popped = key;
    theme.settings.accentOverride = accent;
  }
</script>

<div class="swatches" role="group" aria-label="Accent">
  <button
    type="button"
    class={['swatch', 'auto', popped === 'auto' && 'pop']}
    aria-label="From the artwork"
    title="From the artwork"
    aria-pressed={theme.settings.accentOverride === null}
    onclick={() => pick('auto', null)}
  ></button>
  {#each ACCENT_SWATCHES as swatch (swatch.name)}
    <button
      type="button"
      class={['swatch', 'swatch-chip', popped === swatch.name && 'pop']}
      style="--swatch-h: {swatch.h}; --swatch-c: {swatch.c}"
      aria-label="{swatch.name} accent"
      title={swatch.name}
      aria-pressed={isAccent(swatch.h, swatch.c)}
      onclick={() => pick(swatch.name, { h: swatch.h, c: swatch.c })}
    ></button>
  {/each}
</div>

<style>
  .swatches {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.625rem;
  }

  .swatch {
    width: 1.75rem;
    height: 1.75rem;
    padding: 0;
    border: 2px solid transparent;
    border-radius: 999px;
  }

  .swatch[aria-pressed='true'] {
    box-shadow: 0 0 0 2px var(--bg-surface), 0 0 0 4px var(--text-primary);
  }

  /* "From the artwork": a ring of the fixed tones, so it reads as any colour. */
  .auto {
    background: conic-gradient(
      from 0deg,
      var(--tone-pink),
      var(--tone-amber),
      var(--tone-green),
      var(--tone-blue),
      var(--tone-violet),
      var(--tone-pink)
    );
  }
</style>
