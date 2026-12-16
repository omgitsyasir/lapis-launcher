<script lang="ts">
  import type { DiscordForm } from '../../discord-types';
  import ApplicationIdInput from './ApplicationIdInput.svelte';
  import OptionRow from './OptionRow.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<OptionRow {form} option="largeImageText">
  {#snippet children(value, set)}
    <input type="text" aria-label="Large image hover text" maxlength="128" {value} oninput={(event) => set(event.currentTarget.value)} />
  {/snippet}
</OptionRow>
{#if form.mode === 'game'}
  <OptionRow {form} option="applicationId">
    {#snippet children(value, set)}
      <ApplicationIdInput {value} onchange={set} />
    {/snippet}
  </OptionRow>
{/if}
