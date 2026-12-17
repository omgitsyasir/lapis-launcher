<script lang="ts">
  import { untrack } from 'svelte';
  import { profile } from '../../stores/profile.svelte';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import PrivacySection from './identity/PrivacySection.svelte';
  import ProfileSection from './identity/ProfileSection.svelte';
  import RecoverySection from './identity/RecoverySection.svelte';
  import SteamSection from './identity/SteamSection.svelte';

  const state = $derived(userIdentity.unavailable ? null : (userIdentity.state?.state ?? null));

  $effect(() => {
    if (state === 'ready') untrack(() => void (profile.loaded || profile.loading || profile.load()));
  });
</script>

{#if state === 'none'}
  <Notice tone="info" boxed>Set up your identity to get a profile and friends.</Notice>
  <p class="setup"><Button variant="primary" onclick={() => userIdentity.open()}>Set up identity</Button></p>
{:else if state === 'ready'}
  {#if profile.loaded}
    <ProfileSection />
    <PrivacySection />
    <RecoverySection />
  {:else if profile.error}
    <Notice tone="error" error={profile.error} />
  {/if}
{/if}
<SteamSection />

<style>
  .setup {
    margin: var(--space-3) 0 var(--space-4);
  }
</style>
