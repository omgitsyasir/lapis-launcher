<script lang="ts">
  import {
    GROUP_TITLES, MEMBER_CHOICES, STEAM_CHOICES, UNRESOLVED_CHOICES,
  } from '../../discord-options';
  import type { DiscordForm } from '../../discord-types';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import ChoiceSelect from './ChoiceSelect.svelte';
  import OptionalNumber from './OptionalNumber.svelte';
  import OptionRow from './OptionRow.svelte';
  import TextLineEditor from './TextLineEditor.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<SectionHeader level={3} title={GROUP_TITLES.text} />
<OptionRow {form} option="memberList">
  {#snippet children(value, set)}
    <ChoiceSelect label="Member-list text" {value} choices={MEMBER_CHOICES} onchange={set} />
  {/snippet}
</OptionRow>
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
<OptionRow {form} option="steamFields">
  {#snippet children(value, set)}
    <ChoiceSelect label="Steam fields" {value} choices={STEAM_CHOICES} onchange={set} />
  {/snippet}
</OptionRow>
{#if form.settings.steamFields === 'keys'}
  <OptionRow {form} option="steamKeys">
    {#snippet children(value, set)}
      <input
        type="text"
        aria-label="Chosen fields"
        placeholder="status, score"
        value={value.join(', ')}
        oninput={(event) =>
          set(event.currentTarget.value.split(',').map((key) => key.trim()).filter(Boolean))}
      />
    {/snippet}
  </OptionRow>
{/if}
<OptionRow {form} option="unresolved">
  {#snippet children(value, set)}
    <ChoiceSelect label="Unreadable text" {value} choices={UNRESOLVED_CHOICES} onchange={set} />
  {/snippet}
</OptionRow>
{#if form.settings.unresolved === 'fallback'}
  <OptionRow {form} option="fallbackText">
    {#snippet children(value, set)}
      <input type="text" aria-label="Fallback text" maxlength="64" {value} oninput={(event) => set(event.currentTarget.value)} />
    {/snippet}
  </OptionRow>
{/if}
<OptionRow {form} option="achievementFlashSeconds">
  {#snippet children(value, set)}
    <OptionalNumber label="Achievement flash" {value} unit="seconds" start={10} max={300} onchange={set} />
  {/snippet}
</OptionRow>
<OptionRow {form} option="party">
  {#snippet children(value, set)}
    <Toggle label="Party size" checked={value} onchange={set} />
  {/snippet}
</OptionRow>
