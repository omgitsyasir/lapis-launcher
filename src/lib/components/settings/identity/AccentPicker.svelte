<script lang="ts">
  import { ACCENT_SWATCHES } from '../../../styles/accents';

  type Props = { value: string | null; onchange: (hex: string | null) => void };

  let { value, onchange }: Props = $props();
</script>

<div class="picker" role="radiogroup" aria-label="Accent colour">
  <button type="button" role="radio" aria-checked={value === null} class={['chip', 'none', value === null && 'on']} onclick={() => onchange(null)}>
    None
  </button>
  {#each ACCENT_SWATCHES as swatch (swatch.id)}
    <button
      type="button"
      role="radio"
      aria-checked={value === swatch.hex}
      aria-label={swatch.label}
      title={swatch.label}
      class={['chip', 'swatch', value === swatch.hex && 'on']}
      style="--swatch:{swatch.hex}"
      onclick={() => onchange(swatch.hex)}
    ></button>
  {/each}
</div>

<style>
  .picker {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .chip {
    min-height: 1.75rem;
    border: 2px solid var(--border-subtle);
    border-radius: 999px;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .none {
    padding: 0 var(--space-3);
  }

  .swatch {
    width: 1.75rem;
    background: var(--swatch);
  }

  .on {
    border-color: var(--text);
    color: var(--text);
  }
</style>
