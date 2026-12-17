<script lang="ts">
  import { untrack } from 'svelte';
  import { friendly } from '../../../play-errors';
  import { STEAM_LANGUAGES } from '../../../steam-languages';
  import { randomAccountId } from '../../../store-id-change';
  import { accountIdFromSteamId64, steamId64FromAccountId } from '../../../store-id';
  import { friends } from '../../../stores/friends.svelte';
  import { identity } from '../../../stores/identity.svelte';
  import { storeIdMigration } from '../../../stores/store-id-migration.svelte';
  import { userIdentity } from '../../../stores/user-identity.svelte';
  import Button from '../../ui/Button.svelte';
  import User from 'lucide-svelte/icons/user';
  import Hash from 'lucide-svelte/icons/hash';
  import Languages from 'lucide-svelte/icons/languages';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import SettingsRow from '../../ui/SettingsRow.svelte';
  import Notice from '../../patterns/Notice.svelte';

  let name = $state('');
  let steamId = $state('');
  let language = $state('english');
  let confirmingNew = $state(false);
  let saved = $state(false);
  let idProblem = $state<string | null>(null);

  const ready = $derived(userIdentity.state?.state === 'ready');
  // Saves follow a new ID only with an identity and a core that can move them.
  const movesSaves = $derived(ready && storeIdMigration.canMove);
  const intro = $derived(
    [
      "Written to the Steam emulator's configs.user.ini when a game starts, and used for save paths that name the account ({StoreUserId}). If you have no Steam account, a fake ID is made for you once and kept.",
      ready ? 'The name friends see is your profile name above; this one is what games see.' : '',
      identity.value?.generated ? 'This is the ID Lapis made for you. Change it only if you need a particular one.' : '',
    ]
      .filter(Boolean)
      .join(' '),
  );

  $effect(() => {
    const value = identity.value;
    if (!value) return;
    name = value.accountName;
    steamId = value.steamId64;
    language = value.language;
  });

  // Loads on open, and again when a pending change of the Steam ID has been carried out.
  $effect(() => {
    void storeIdMigration.pending;
    untrack(() => void identity.load());
  });

  /** Another Steam ID: through the store-id migration, so saves follow it. */
  async function changeId(next: string): Promise<boolean> {
    const result = await storeIdMigration.change(next);
    if (result.kind === 'invalid') idProblem = result.message ?? 'That ID is not valid.';
    if (result.kind === 'applied') await identity.load();
    return result.kind === 'applied' || result.kind === 'same';
  }

  async function save(): Promise<void> {
    saved = false;
    idProblem = null;
    const current = identity.value;
    // The fields are reset from the stored value once it has been saved, so take them first.
    const wanted = steamId.trim();
    const changing = ready && wanted !== current?.steamId64;
    // The name and language go in with the OLD id; the id itself follows through the migration.
    saved = await identity.save({
      accountName: name, steamId64: changing ? (current?.steamId64 ?? steamId) : steamId, language,
      generated: current?.generated ?? false,
    });
    if (saved && changing) saved = await changeId(wanted);
    // A refused ID stays in the field, so it can be corrected.
    if (idProblem) steamId = wanted;
  }

  async function regenerate(): Promise<void> {
    confirmingNew = false;
    saved = false;
    idProblem = null;
    if (!ready) return void (await identity.regenerate());
    const avoid = new Set(friends.steamAccountIds);
    if (identity.value) avoid.add(String(accountIdFromSteamId64(identity.value.steamId64)));
    saved = await changeId(steamId64FromAccountId(randomAccountId(avoid)));
  }
</script>

<SettingsSection title="Steam account" description={intro}>
  <SettingsRow title="Account name" icon={User} description="1 to 32 characters. No = sign, and not starting with [.">
    {#snippet control()}
      <input bind:value={name} type="text" maxlength="32" aria-label="Account name" />
    {/snippet}
  </SettingsRow>
  <SettingsRow title="Steam ID64" icon={Hash} description="A 17-digit ID of a personal account.">
    {#snippet control()}
      <input bind:value={steamId} class="mono" type="text" inputmode="numeric" aria-label="Steam ID64" aria-invalid={idProblem !== null} />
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
  {#if idProblem}
    <div class="problem"><Notice tone="error">{idProblem}</Notice></div>
  {/if}
  <SettingsRow title="Language" icon={Languages} description="What games that ask Steam for the language are told.">
    {#snippet control()}
      <select bind:value={language} aria-label="Language">
        {#each STEAM_LANGUAGES as item (item.code)}
          <option value={item.code}>{item.name}</option>
        {/each}
      </select>
    {/snippet}
  </SettingsRow>
</SettingsSection>
{#if confirmingNew}
  <Notice tone="warn">
    {#if movesSaves}
      Your save folders are renamed to match, and a snapshot is taken first.
    {:else}
      A new ID starts a new save folder for emulated games; saves made under the old ID are not
      moved. Replace it?
    {/if}
  </Notice>
{/if}
<p class="actions">
  <Button variant="primary" disabled={identity.busy} onclick={() => void save()}>Save</Button>
  {#if saved}<span class="muted" role="status">Saved.</span>{/if}
  <!-- Kept mounted so a newly generated ID is announced (the description is not a live region). -->
  <span class="sr-only" role="status">{identity.value?.generated ? 'Lapis made a new Steam ID for you.' : ''}</span>
</p>
{#if identity.error}
  <Notice tone="error">{friendly(identity.error)} ({identity.error.code})</Notice>
{/if}

<style>
  .actions {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-top: var(--space-3);
  }

  .problem {
    padding: 0 var(--space-4) var(--space-3);
  }

  input.mono {
    min-width: 12rem;
  }
</style>
