<script lang="ts">
  import { NAME_CHOICES } from '../../discord-options';
  import type { DiscordForm } from '../../discord-types';
  import ChoiceSelect from './ChoiceSelect.svelte';
  import OptionRow from './OptionRow.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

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
{/if}
