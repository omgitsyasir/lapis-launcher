<script lang="ts">
  import { userIdentity } from '../../../stores/user-identity.svelte';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import Button from '../../ui/Button.svelte';
  import SettingsRow from '../../ui/SettingsRow.svelte';
  import KeyRound from 'lucide-svelte/icons/key-round';
  import KitDialog from './KitDialog.svelte';

  let open = $state(false);

  const madeOn = (iso: string): string => new Date(iso).toLocaleDateString(undefined, { dateStyle: 'long' });
</script>

<SettingsSection title="Recovery kit">
  <SettingsRow
    title={userIdentity.kitMadeAt ? `Last kit made on ${madeOn(userIdentity.kitMadeAt)}` : 'You have not made a recovery kit.'}
    icon={KeyRound}
    description="A kit gets your identity back if you lose every device."
  >
    {#snippet control()}<Button onclick={() => (open = true)}>Make a new kit</Button>{/snippet}
  </SettingsRow>
</SettingsSection>
{#if open}<KitDialog onclose={() => (open = false)} />{/if}
