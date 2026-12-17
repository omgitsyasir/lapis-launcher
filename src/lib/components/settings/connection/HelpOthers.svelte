<script lang="ts">
  import Share2 from 'lucide-svelte/icons/share-2';
  import Users from 'lucide-svelte/icons/users';
  import Gauge from 'lucide-svelte/icons/gauge';
  import { relayChoices } from '../../../connection-logic';
  import type { ConnectionSettings } from '../../../connection-types';
  import Notice from '../../patterns/Notice.svelte';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import SettingsRow from '../../ui/SettingsRow.svelte';
  import Toggle from '../../ui/Toggle.svelte';

  type Props = {
    /** The saved settings; a change saves at once with the saved lists. */
    settings: ConnectionSettings;
    busy: boolean;
    onsave: (next: ConnectionSettings) => void;
  };

  let { settings, busy, onsave }: Props = $props();
</script>

<SettingsSection title="Help others connect">
  <SettingsRow
    title="Help my devices connect"
    icon={Share2}
    description="Your other devices can use this PC to find each other and to relay when they cannot connect directly. Best on a desktop that stays on and is reachable; a laptop that sleeps is a poor helper."
  >
    {#snippet control()}
      <Toggle
        checked={settings.helpDevices}
        label="Help my devices connect"
        disabled={busy}
        onchange={(next) => onsave({ ...settings, helpDevices: next })}
      />
    {/snippet}
  </SettingsRow>
  <SettingsRow
    title="Also help friends"
    icon={Users}
    description="Friends can use this PC the same way. It never changes what a friend can see or do, only who may use this PC to find and relay."
  >
    {#snippet control()}
      <Toggle
        checked={settings.helpFriends}
        label="Also help friends"
        disabled={busy || !settings.helpDevices}
        onchange={(next) => onsave({ ...settings, helpFriends: next })}
      />
    {/snippet}
  </SettingsRow>
  <SettingsRow
    title="Relay speed limit"
    icon={Gauge}
    description="The limit is per device and direction, not in total."
  >
    {#snippet control()}
      <select
        aria-label="Relay speed limit"
        disabled={busy}
        value={String(settings.relayMaxBytesPerSec)}
        onchange={(event) => onsave({ ...settings, relayMaxBytesPerSec: Number(event.currentTarget.value) })}
      >
        {#each relayChoices as choice (choice.bytes)}
          <option value={String(choice.bytes)}>{choice.label}</option>
        {/each}
      </select>
    {/snippet}
  </SettingsRow>
</SettingsSection>
{#if settings.relayMaxBytesPerSec === 0}
  <div class="note">
    <Notice tone="warn" boxed>No limit means a friend can use all of this PC's upload while relaying.</Notice>
  </div>
{/if}

<style>
  .note {
    margin: calc(var(--space-2) * -1) 0 var(--space-5);
  }
</style>
