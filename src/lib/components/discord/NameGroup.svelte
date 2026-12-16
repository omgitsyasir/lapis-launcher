<script lang="ts">
  import { GROUP_TITLES, NAME_CHOICES } from '../../discord-options';
  import type { DiscordForm } from '../../discord-types';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import ChoiceSelect from './ChoiceSelect.svelte';
  import OptionRow from './OptionRow.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<SectionHeader level={3} title={GROUP_TITLES.name} />
<OptionRow {form} option="name">
  {#snippet children(value, set)}
    <ChoiceSelect label="Name" {value} choices={NAME_CHOICES} onchange={set} />
  {/snippet}
</OptionRow>
{#if form.mode === 'game'}
  <OptionRow {form} option="applicationId">
    {#snippet children(value, set)}
      <input
        type="text"
        inputmode="numeric"
        aria-label="Discord application id"
        placeholder="Lapis's own"
        maxlength="32"
        {value}
        oninput={(event) => set(event.currentTarget.value.replace(/\D/g, ''))}
      />
    {/snippet}
  </OptionRow>
{:else}
  <p class="hint">A game can carry its own Discord application id in Edit Game.</p>
{/if}

{#if form.mode === 'defaults'}
  <SectionHeader level={3} title={GROUP_TITLES.outside} />
  <OptionRow {form} option="browsing">
    {#snippet children(value, set)}
      <Toggle label="Browsing library" checked={value} onchange={set} />
    {/snippet}
  </OptionRow>
{/if}
