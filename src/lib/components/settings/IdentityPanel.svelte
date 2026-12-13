<script lang="ts">
  import { onMount } from 'svelte';
  import { friendly } from '../../play-errors';
  import { STEAM_LANGUAGES } from '../../steam-languages';
  import { identity } from '../../stores/identity.svelte';
  import Button from '../ui/Button.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';

  let name = $state('');
  let steamId = $state('');
  let language = $state('english');
  let confirmingNew = $state(false);
  let saved = $state(false);

  $effect(() => {
    const value = identity.value;
    if (!value) return;
    name = value.accountName;
    steamId = value.steamId64;
    language = value.language;
  });

  onMount(() => void identity.load());

  async function save(): Promise<void> {
    saved = false;
    const current = identity.value;
    saved = await identity.save({
      accountName: name, steamId64: steamId, language, generated: current?.generated ?? false,
    });
  }

  async function regenerate(): Promise<void> {
    confirmingNew = false;
    saved = false;
    await identity.regenerate();
  }
</script>

<p class="muted">
  Written to the Steam emulator's <span class="mono">configs.user.ini</span> when a game starts,
  and used for save paths that name the account ({'{StoreUserId}'}). If you have no Steam
  account, a fake ID is made for you once and kept.
</p>
{#if identity.value?.generated}
  <p class="muted" role="status">This is the ID Lapis made for you. Change it only if you need a particular one.</p>
{/if}
<SettingsRow title="Account name" description="1 to 32 characters. No = sign, and not starting with [.">
  {#snippet control()}
    <input bind:value={name} type="text" maxlength="32" aria-label="Account name" />
  {/snippet}
</SettingsRow>
<SettingsRow title="Steam ID64" description="A 17-digit ID of a personal account.">
  {#snippet control()}
    <input bind:value={steamId} class="mono" type="text" inputmode="numeric" aria-label="Steam ID64" />
    {#if confirmingNew}
      <Button variant="primary" disabled={identity.busy} onclick={() => void regenerate()}>
        Replace the ID
      </Button>
      <Button variant="ghost" onclick={() => (confirmingNew = false)}>Cancel</Button>
    {:else}
      <Button disabled={identity.busy} onclick={() => (confirmingNew = true)}>Generate new</Button>
    {/if}
  {/snippet}
</SettingsRow>
{#if confirmingNew}
  <p class="muted" role="status">
    A new ID starts a new save folder for emulated games; saves made under the old ID are not
    moved. Replace it?
  </p>
{/if}
<SettingsRow title="Language" description="What games that ask Steam for the language are told.">
  {#snippet control()}
    <select bind:value={language} aria-label="Language">
      {#each STEAM_LANGUAGES as item (item.code)}
        <option value={item.code}>{item.name}</option>
      {/each}
    </select>
  {/snippet}
</SettingsRow>
<p class="actions">
  <Button variant="primary" disabled={identity.busy} onclick={() => void save()}>Save</Button>
  {#if saved}<span class="muted" role="status">Saved.</span>{/if}
</p>
{#if identity.error}
  <p class="error" role="alert">
    {friendly(identity.error)} <span class="mono">{identity.error.code}</span>
  </p>
{/if}

<style>
  .actions {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-top: 0.875rem;
  }

  .error {
    margin-top: 0.5rem;
    color: var(--status-error);
  }

  input.mono {
    min-width: 12rem;
  }
</style>
