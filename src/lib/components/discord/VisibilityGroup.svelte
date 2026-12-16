<script lang="ts">
  import { PRIVACY_CHOICES } from '../../discord-options';
  import type { DiscordForm } from '../../discord-types';
  import Toggle from '../ui/Toggle.svelte';
  import ChoiceSelect from './ChoiceSelect.svelte';
  import OptionRow from './OptionRow.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<OptionRow {form} option="enabled">
  {#snippet children(value, set)}
    <Toggle label="Show presence" checked={value} onchange={set} />
  {/snippet}
</OptionRow>
<OptionRow {form} option="privacy">
  {#snippet children(value, set)}
    <ChoiceSelect label="Privacy level" {value} choices={PRIVACY_CHOICES} onchange={set} />
  {/snippet}
</OptionRow>
