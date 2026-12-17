<script lang="ts">
  import { checkDiscovery, checkRelay } from '../../../connection-logic';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import ServerList from './ServerList.svelte';

  type Props = { discovery: string[]; relays: string[] };

  let { discovery = $bindable(), relays = $bindable() }: Props = $props();
</script>

<details>
  <summary>Advanced</summary>
  <p class="hint">Lapis never suggests public servers. Add only servers you run or trust.</p>
  <SettingsSection title="Discovery servers">
    <ServerList
      label="discovery server"
      bind:items={discovery}
      check={checkDiscovery}
      placeholder="https://discovery.example.net/?id=SERVER-DEVICE-ID"
      emptyNote="No discovery servers."
    />
  </SettingsSection>
  <SettingsSection title="Relay servers">
    <ServerList
      label="relay server"
      bind:items={relays}
      check={checkRelay}
      placeholder="relay://relay.example.net:22067/?id=RELAY-DEVICE-ID"
      emptyNote="No relay servers."
    />
  </SettingsSection>
</details>

<style>
  details {
    margin-bottom: var(--space-5);
  }

  summary {
    cursor: pointer;
    margin-bottom: var(--space-2);
    font-size: var(--text-label);
    font-weight: 650;
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .hint {
    margin: 0 0 var(--space-3);
  }
</style>
