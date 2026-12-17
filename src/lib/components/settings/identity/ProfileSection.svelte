<script lang="ts">
  import { untrack } from 'svelte';
  import { documentFieldErrors, friendErrorText } from '../../../friend-errors';
  import { fingerprintOf } from '../../../friend-rows';
  import { MAX_NAME_CHARS, MAX_STATUS_CHARS } from '../../../profile-types';
  import { copyText } from '../../../p2p-status';
  import { profile } from '../../../stores/profile.svelte';
  import { userIdentity } from '../../../stores/user-identity.svelte';
  import type { EngineError } from '../../../types';
  import Notice from '../../patterns/Notice.svelte';
  import SaveBar from '../../patterns/SaveBar.svelte';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import Button from '../../ui/Button.svelte';
  import SettingsRow from '../../ui/SettingsRow.svelte';
  import AccentPicker from './AccentPicker.svelte';
  import AvatarField from './AvatarField.svelte';
  import UserRound from 'lucide-svelte/icons/user-round';
  import MessageSquare from 'lucide-svelte/icons/message-square';
  import Palette from 'lucide-svelte/icons/palette';
  import Hash from 'lucide-svelte/icons/hash';
  import Camera from 'lucide-svelte/icons/camera';

  const length = (text: string): number => [...text].length;
  const clip = (text: string, most: number): string => [...text].slice(0, most).join('');

  let name = $state('');
  let status = $state('');
  let accent = $state<string | null>(null);
  let saved = $state(false);
  let copied = $state(false);
  let failure = $state<EngineError | null>(null);

  const stored = $derived(profile.docs?.profile);
  const dirty = $derived(
    name !== (stored?.displayName ?? '') || status !== (stored?.statusText ?? '') || accent !== (stored?.accent ?? null),
  );
  const nameLength = $derived(length(name.trim()));
  const localName = $derived(
    nameLength < 1 ? 'Enter a name.' : nameLength > MAX_NAME_CHARS ? `A name is at most ${MAX_NAME_CHARS} characters.` : null,
  );
  const fields = $derived(failure ? documentFieldErrors(failure) : {});
  const nameError = $derived(localName ?? fields['/displayName'] ?? null);
  const userId = $derived(userIdentity.state?.state === 'ready' ? userIdentity.state.userId : '');

  function reset(): void {
    name = stored?.displayName ?? '';
    status = stored?.statusText ?? '';
    accent = stored?.accent ?? null;
    failure = null;
  }

  reset();

  // Follows the engine's copy until the user has edited something.
  $effect(() => {
    void stored;
    untrack(() => {
      if (!dirty) reset();
    });
  });

  async function save(): Promise<void> {
    saved = false;
    failure = await profile.saveProfile({
      displayName: name.trim(),
      statusText: status,
      ...(accent ? { accent } : {}),
    });
    saved = failure === null;
  }

  function copyId(): void {
    copyText(userId);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }
</script>

<SettingsSection title="Your profile" description="What your friends see.">
  <SettingsRow title="Photo" icon={Camera}>
    {#snippet control()}<AvatarField />{/snippet}
  </SettingsRow>
  <SettingsRow title="Display name" icon={UserRound} description="1 to 64 characters.">
    {#snippet control()}
      <div class="stack">
        <input bind:value={name} type="text" aria-label="Display name" aria-invalid={nameError !== null} />
        {#if nameError}<Notice tone="error">{nameError}</Notice>{/if}
      </div>
    {/snippet}
  </SettingsRow>
  <SettingsRow title="Status" icon={MessageSquare} description="A line under your name.">
    {#snippet control()}
      <div class="stack">
        <textarea
          rows="2"
          aria-label="Status text"
          value={status}
          oninput={(event) => {
            status = clip(event.currentTarget.value, MAX_STATUS_CHARS);
            event.currentTarget.value = status;
          }}
        ></textarea>
        <span class="hint counter" aria-live="polite">{length(status)}/{MAX_STATUS_CHARS}</span>
        {#if fields['/statusText']}<Notice tone="error">{fields['/statusText']}</Notice>{/if}
      </div>
    {/snippet}
  </SettingsRow>
  <SettingsRow title="Accent" icon={Palette} description="A colour on your card for friends.">
    {#snippet control()}<AccentPicker value={accent} onchange={(hex) => (accent = hex)} />{/snippet}
  </SettingsRow>
  <SettingsRow title="Your ID" icon={Hash} description="Friends see these four characters next to your name.">
    {#snippet control()}
      <span class="mono">{fingerprintOf(userId)}</span>
      <Button onclick={copyId}>{copied ? 'Copied' : 'Copy'}</Button>
    {/snippet}
  </SettingsRow>
</SettingsSection>
{#if saved && !dirty}<p class="muted" role="status">Saved.</p>{/if}
{#if failure && Object.keys(fields).length === 0}<Notice tone="error">{friendErrorText(failure)}</Notice>{/if}
{#if profile.error}<Notice tone="error" error={profile.error} />{/if}
<div class="dock">
  <SaveBar
    {dirty}
    busy={profile.busy.profile}
    saveDisabled={nameError !== null}
    onsave={() => void save()}
    ondiscard={reset}
  />
</div>

<style>
  .stack {
    display: grid;
    gap: var(--space-1);
    min-width: 16rem;
  }

  textarea {
    padding: 0.375rem 0.625rem;
    color: inherit;
    font: inherit;
    resize: vertical;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
  }

  .counter {
    justify-self: end;
  }

  .dock {
    position: sticky;
    bottom: 0;
    height: 0;
  }
</style>
