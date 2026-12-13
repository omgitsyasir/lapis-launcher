<script lang="ts">
  import { onMount } from 'svelte';
  import { api, toEngineError } from '../../api';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';

  let configured = $state<boolean | null>(null);
  let key = $state('');
  let error = $state<EngineError | null>(null);
  let busy = $state(false);

  onMount(async () => {
    try {
      configured = (await api.steamKeyStatus()).configured;
    } catch (caught) {
      error = toEngineError(caught);
    }
  });

  async function write(value: string): Promise<void> {
    busy = true;
    error = null;
    try {
      configured = (await api.setSteamKey(value)).configured;
      key = '';
    } catch (caught) {
      error = toEngineError(caught);
    }
    busy = false;
  }
</script>

<SettingsRow
  title="Steam Web API key (lapis-meta-steam)"
  description="Optional. Only used to fetch achievements. The key is stored for the provider and never shown again."
>
  {#snippet control()}
    {#if configured !== null}
      <Pill tone={configured ? 'installed' : 'neutral'}>{configured ? 'Key set' : 'No key'}</Pill>
    {/if}
    <form
      onsubmit={(event) => {
        event.preventDefault();
        void write(key);
      }}
    >
      <input
        bind:value={key}
        type="password"
        autocomplete="off"
        spellcheck="false"
        placeholder="32-character key"
        aria-label="Steam Web API key"
      />
      <Button variant="primary" type="submit" disabled={busy || !key.trim()}>Save</Button>
      <Button disabled={busy || !configured} onclick={() => void write('')}>Clear</Button>
    </form>
  {/snippet}
</SettingsRow>
{#if error}
  <p class="error" role="alert">{error.message} ({error.code})</p>
{/if}

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  .error {
    margin-top: 0.5rem;
    color: var(--status-error);
  }
</style>
