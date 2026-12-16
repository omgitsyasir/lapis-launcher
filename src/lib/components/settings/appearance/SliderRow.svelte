<script lang="ts">
  import type { IconComponent } from '../../../icon';
  import SettingsRow from '../../ui/SettingsRow.svelte';

  type Props = {
    title: string;
    description: string;
    icon: IconComponent;
    min: number;
    max: number;
    step: number;
    value: number;
    unit: string;
    onchange: (value: number) => void;
  };

  let { title, description, icon, min, max, step, value, unit, onchange }: Props = $props();
</script>

<SettingsRow {title} {icon} {description}>
  {#snippet control()}
    <input
      type="range"
      {min}
      {max}
      {step}
      {value}
      aria-label={title}
      oninput={(event) => onchange(event.currentTarget.valueAsNumber)}
    />
    <output class="mono">{value}{unit}</output>
  {/snippet}
</SettingsRow>

<style>
  input {
    width: 10rem;
    max-width: 100%;
    accent-color: var(--accent);
  }

  output {
    min-width: 3rem;
    text-align: right;
    color: var(--text-secondary);
  }
</style>
