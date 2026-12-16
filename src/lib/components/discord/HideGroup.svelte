<script lang="ts">
  import type { DiscordForm } from '../../discord-types';
  import Toggle from '../ui/Toggle.svelte';
  import OptionalNumber from './OptionalNumber.svelte';
  import OptionRow from './OptionRow.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

{#if form.mode === 'defaults'}
  <OptionRow {form} option="hideAdult">
    {#snippet children(value, set)}
      <Toggle label="Hide adult games" checked={value} onchange={set} />
    {/snippet}
  </OptionRow>
{/if}
<OptionRow {form} option="hideUnfocused">
  {#snippet children(value, set)}
    <Toggle label="Hide when unfocused" checked={value} onchange={set} />
  {/snippet}
</OptionRow>
<OptionRow {form} option="idleHideMinutes">
  {#snippet children(value, set)}
    <OptionalNumber label="Hide when idle" {value} unit="minutes" start={10} max={1440} onchange={set} />
  {/snippet}
</OptionRow>
