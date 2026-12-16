<script lang="ts">
  import { GROUP_TITLES } from '../../discord-options';
  import type { DiscordForm } from '../../discord-types';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import ButtonsEditor from './ButtonsEditor.svelte';
  import OptionRow from './OptionRow.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<SectionHeader level={3} title={GROUP_TITLES.buttons} />
<OptionRow {form} option="buttons" wide>
  {#snippet children(value, set)}
    <ButtonsEditor buttons={value} onchange={set} />
  {/snippet}
</OptionRow>
