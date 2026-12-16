<script lang="ts">
  import type { DiscordForm } from '../../discord-types';
  import ButtonsEditor from './ButtonsEditor.svelte';
  import OptionRow from './OptionRow.svelte';
  import TextLineEditor from './TextLineEditor.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<OptionRow {form} option="line1" wide>
  {#snippet children(value, set)}
    <TextLineEditor label="Line 1" line={value} onchange={set} />
  {/snippet}
</OptionRow>
<OptionRow {form} option="line2" wide>
  {#snippet children(value, set)}
    <TextLineEditor label="Line 2" line={value} onchange={set} />
  {/snippet}
</OptionRow>
<OptionRow {form} option="buttons" wide>
  {#snippet children(value, set)}
    <ButtonsEditor buttons={value} onchange={set} />
  {/snippet}
</OptionRow>
