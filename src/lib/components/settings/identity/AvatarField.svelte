<script lang="ts">
  import { friendErrorText } from '../../../friend-errors';
  import { profile } from '../../../stores/profile.svelte';
  import type { EngineError } from '../../../types';
  import Notice from '../../patterns/Notice.svelte';
  import Button from '../../ui/Button.svelte';
  import User from 'lucide-svelte/icons/user';

  let picker = $state<HTMLInputElement>();
  let problem = $state<EngineError | null>(null);

  const hasAvatar = $derived(Boolean(profile.docs?.profile?.avatar));

  async function chosen(event: Event & { currentTarget: HTMLInputElement }): Promise<void> {
    const file = event.currentTarget.files?.[0];
    event.currentTarget.value = '';
    if (!file) return;
    problem = await profile.chooseAvatar(file);
  }

  async function remove(): Promise<void> {
    problem = await profile.removeAvatar();
  }
</script>

<div class="field">
  <div class="frame">
    {#if profile.avatarUrl}
      <img src={profile.avatarUrl} alt="Your avatar" />
    {:else}
      <User size="2rem" strokeWidth={1.5} aria-hidden="true" />
    {/if}
  </div>
  <div class="side">
    <div class="buttons">
      <input bind:this={picker} class="sr-only" type="file" accept="image/*" aria-label="Photo file" tabindex="-1" onchange={chosen} />
      <Button disabled={profile.busy.avatar} onclick={() => picker?.click()}>
        {profile.busy.avatar ? 'Working…' : 'Choose photo'}
      </Button>
      {#if hasAvatar}
        <Button variant="ghost" disabled={profile.busy.avatar} onclick={() => void remove()}>Remove photo</Button>
      {/if}
    </div>
    <p class="hint">Saved as a WebP or PNG up to 512 x 512 and 256 KiB.</p>
    {#if problem}<Notice tone="error">{friendErrorText(problem)}</Notice>{/if}
  </div>
</div>

<style>
  .field {
    display: flex;
    align-items: center;
    gap: var(--space-4);
  }

  .frame {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 5rem;
    height: 5rem;
    overflow: hidden;
    border: 1px solid var(--border-subtle);
    border-radius: 50%;
    background: var(--bg-surface);
    color: var(--text-muted);
  }

  .frame img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .side {
    display: grid;
    gap: var(--space-2);
  }

  .buttons {
    display: flex;
    gap: var(--space-2);
  }
</style>
