<script lang="ts">
  import type { DiscordForm } from '../../discord-types';
  import Toggle from '../ui/Toggle.svelte';
  import OptionRow from './OptionRow.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<OptionRow {form} option="browsing">
  {#snippet children(value, set)}
    <Toggle label="Browsing library" checked={value} onchange={set} />
  {/snippet}
</OptionRow>
