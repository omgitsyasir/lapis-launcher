<script lang="ts">
  import { GROUP_TITLES, PRIVACY_CHOICES } from '../../discord-options';
  import type { DiscordForm } from '../../discord-types';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import ChoiceSelect from './ChoiceSelect.svelte';
  import OptionalNumber from './OptionalNumber.svelte';
  import OptionRow from './OptionRow.svelte';
  import RulesEditor from './RulesEditor.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<SectionHeader level={3} title={GROUP_TITLES.visibility} />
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
{#if form.mode === 'defaults'}
  <OptionRow {form} option="rules" wide>
    {#snippet children(value, set)}
      <RulesEditor rules={value} tags={form.tags} collections={form.collections} onchange={set} />
    {/snippet}
  </OptionRow>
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
