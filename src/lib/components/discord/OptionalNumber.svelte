<script lang="ts">
  import Toggle from '../ui/Toggle.svelte';

  type Props = {
    label: string;
    value: number | null;
    /** What the number counts: "minutes", "seconds". */
    unit: string;
    /** The number when it is turned on. */
    start: number;
    max: number;
    onchange: (value: number | null) => void;
  };

  let { label, value, unit, start, max, onchange }: Props = $props();
</script>

<Toggle {label} checked={value !== null} onchange={(on) => onchange(on ? start : null)} />
{#if value !== null}
  <input
    type="number"
    min="1"
    {max}
    step="1"
    aria-label="{label} ({unit})"
    {value}
    oninput={(event) => {
      const n = event.currentTarget.valueAsNumber;
      if (Number.isInteger(n) && n >= 1 && n <= max) onchange(n);
    }}
  />
  <span class="muted">{unit}</span>
{/if}

<style>
  input {
    width: 5rem;
  }
</style>
