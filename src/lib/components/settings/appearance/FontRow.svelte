<script lang="ts">
  import type { IconComponent } from '../../../icon';
  import { FONTS, type FontId } from '../../../theme/presets';
  import SettingsRow from '../../ui/SettingsRow.svelte';

  type Props = {
    title: string;
    description: string;
    icon: IconComponent;
    value: FontId;
    onchange: (value: FontId) => void;
  };

  let { title, description, icon, value, onchange }: Props = $props();
</script>

<SettingsRow {title} {icon} {description}>
  {#snippet control()}
    <select aria-label={title} {value} onchange={(event) => onchange(event.currentTarget.value as FontId)}>
      {#each FONTS as font (font.id)}
        <option value={font.id}>{font.name}</option>
      {/each}
    </select>
  {/snippet}
</SettingsRow>
