<script lang="ts">
  import { checkStun, joinNames, stunOperators } from '../../../connection-logic';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import ServerList from './ServerList.svelte';

  type Props = { items: string[]; defaults: string[] };

  let { items = $bindable(), defaults }: Props = $props();

  let operators = $derived(stunOperators(items));
</script>

<SettingsSection title="STUN servers">
  <p class="intro hint">
    STUN servers only tell your PC its public address. No game, save or friend traffic goes through them.
    Each server you list sees your IP address.
    {#if operators.length > 0}
      They are run by {joinNames(operators)}.
    {:else}
      No servers are listed, so none sees your IP address.
    {/if}
  </p>
  <ServerList
    label="STUN server"
    bind:items
    check={checkStun}
    placeholder="stun.example.net:3478"
    emptyNote="With no STUN servers, friends can only reach you if your router opens a port."
    resetLabel="Reset to defaults"
    onreset={() => (items = [...defaults])}
  />
</SettingsSection>

<style>
  .intro {
    margin: 0;
    padding: 0.875rem var(--space-4) 0;
  }
</style>
