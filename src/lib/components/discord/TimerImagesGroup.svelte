<script lang="ts">
  import { CLICKABLE_CHOICES, GROUP_TITLES, LARGE_CHOICES, SMALL_CHOICES, TIMER_CHOICES } from '../../discord-options';
  import type { DiscordForm } from '../../discord-types';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import ChoiceSelect from './ChoiceSelect.svelte';
  import OptionRow from './OptionRow.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<SectionHeader level={3} title={GROUP_TITLES.timer} />
<OptionRow {form} option="timer">
  {#snippet children(value, set)}
    <ChoiceSelect label="Timer" {value} choices={TIMER_CHOICES} onchange={set} />
  {/snippet}
</OptionRow>

<SectionHeader level={3} title={GROUP_TITLES.images} />
<OptionRow {form} option="largeImage">
  {#snippet children(value, set)}
    <ChoiceSelect label="Large image" {value} choices={LARGE_CHOICES} onchange={set} />
  {/snippet}
</OptionRow>
<OptionRow {form} option="smallImage">
  {#snippet children(value, set)}
    <ChoiceSelect label="Small image" {value} choices={SMALL_CHOICES} onchange={set} />
  {/snippet}
</OptionRow>
{#if form.settings.smallImage !== 'none'}
  <OptionRow {form} option="smallImageText">
    {#snippet children(value, set)}
      <input
        type="text"
        aria-label="Small image hover text"
        maxlength="128"
        placeholder="Playing on {'{device}'}"
        {value}
        oninput={(event) => set(event.currentTarget.value)}
      />
    {/snippet}
  </OptionRow>
{/if}
<OptionRow {form} option="clickable">
  {#snippet children(value, set)}
    <ChoiceSelect label="Clickable" {value} choices={CLICKABLE_CHOICES} onchange={set} />
  {/snippet}
</OptionRow>
