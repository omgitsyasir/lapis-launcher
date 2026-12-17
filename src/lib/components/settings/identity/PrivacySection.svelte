<script lang="ts">
  import { friendErrorText } from '../../../friend-errors';
  import type { DeviceVisibility } from '../../../profile-types';
  import { profile } from '../../../stores/profile.svelte';
  import type { EngineError } from '../../../types';
  import Notice from '../../patterns/Notice.svelte';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import SettingsRow from '../../ui/SettingsRow.svelte';
  import Toggle from '../../ui/Toggle.svelte';
  import Eye from 'lucide-svelte/icons/eye';
  import Share2 from 'lucide-svelte/icons/share-2';
  import Bell from 'lucide-svelte/icons/bell';

  const VISIBILITY: { id: DeviceVisibility; name: string }[] = [
    { id: 'type', name: 'Device type' },
    { id: 'name', name: 'Device name' },
    { id: 'hidden', name: 'Hidden' },
  ];

  let problem = $state<EngineError | null>(null);

  const settings = $derived(profile.settings);

  async function run(change: Promise<EngineError | null>): Promise<void> {
    problem = await change;
  }
</script>

<SettingsSection title="Privacy">
  <SettingsRow title="Show which device I am on" icon={Eye} description="Friends see only the type of device by default.">
    {#snippet control()}
      <select
        aria-label="Device visibility"
        value={settings?.deviceVisibility ?? 'type'}
        disabled={!settings || profile.busy.visibility}
        onchange={(event) => void run(profile.setVisibility(event.currentTarget.value as DeviceVisibility))}
      >
        {#each VISIBILITY as option (option.id)}
          <option value={option.id}>{option.name}</option>
        {/each}
      </select>
    {/snippet}
  </SettingsRow>
  <SettingsRow title="Let friends pass on my profile" icon={Share2} description="A friend's device may hand your profile to your other friends. Presence is only ever shared as last seen.">
    {#snippet control()}
      <Toggle
        label="Let friends pass on my profile"
        checked={settings?.relay.profile ?? true}
        disabled={!settings || profile.busy.relay}
        onchange={(on) => void run(profile.setRelay({ profile: on }))}
      />
    {/snippet}
  </SettingsRow>
  <SettingsRow title="Let friends pass on my stats" icon={Share2} description="The same for your playtime and achievements. Presence is only ever shared as last seen.">
    {#snippet control()}
      <Toggle
        label="Let friends pass on my stats"
        checked={settings?.relay.stats ?? true}
        disabled={!settings || profile.busy.relay}
        onchange={(on) => void run(profile.setRelay({ stats: on }))}
      />
    {/snippet}
  </SettingsRow>
</SettingsSection>
{#if profile.toastsInGame !== null || profile.toastsError}
  <SettingsSection title="Notifications">
    <SettingsRow title="Friend toasts in games" icon={Bell} description="Show a small notice inside the game when a friend comes online or sends a request.">
      {#snippet control()}
        {#if profile.toastsInGame !== null}
          <Toggle
            label="Friend toasts in games"
            checked={profile.toastsInGame}
            disabled={profile.busy.toasts}
            onchange={(on) => void run(profile.setToastsInGame(on))}
          />
        {/if}
      {/snippet}
    </SettingsRow>
    {#if profile.toastsError}<Notice tone="error">{friendErrorText(profile.toastsError)}</Notice>{/if}
  </SettingsSection>
{/if}
{#if problem}<Notice tone="error">{friendErrorText(problem)}</Notice>{/if}
