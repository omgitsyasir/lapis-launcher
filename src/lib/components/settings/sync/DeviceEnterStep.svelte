<script lang="ts">
  import { api, toEngineError } from '../../../api';
  import type { DeviceLinkResult } from '../../../p2p-types';
  import type { EngineError } from '../../../types';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import Button from '../../ui/Button.svelte';

  let {
    onlinked,
    confirming = $bindable(false),
  }: { onlinked: (result: DeviceLinkResult) => void; confirming?: boolean } = $props();

  let entry = $state('');
  let name = $state('');
  let busy = $state(false);
  let error = $state<EngineError | null>(null);

  const who = $derived(name.trim() || entry.trim());

  async function link(): Promise<void> {
    busy = true;
    error = null;
    try {
      onlinked(await api.p2pDevicePairAccept(entry.trim(), name.trim() || undefined));
    } catch (caught) {
      error = toEngineError(caught);
      confirming = false;
    } finally {
      busy = false;
    }
  }
</script>

{#if confirming}
  <p>
    Link <strong>{who}</strong> as your own device? It will receive your saves, achievements and playtime.
  </p>
  <div class="actions">
    <Button variant="ghost" disabled={busy} onclick={() => (confirming = false)}>Back</Button>
    <Button variant="primary" disabled={busy} onclick={() => void link()}>
      {busy ? 'Linking…' : 'Link device'}
    </Button>
  </div>
{:else}
  <form
    onsubmit={(event) => {
      event.preventDefault();
      error = null;
      confirming = true;
    }}
  >
    <label>
      <span>Code or link from the other device</span>
      <input bind:value={entry} required placeholder="D-… or a link" autocomplete="off" spellcheck="false" />
    </label>
    <label>
      <span>Device name (optional)</span>
      <input bind:value={name} maxlength="64" placeholder="Steam Deck" />
    </label>
    {#if error}<ProblemRow message={error.message} code={error.code} />{/if}
    <div class="actions">
      <Button variant="primary" type="submit" disabled={!entry.trim()}>Continue</Button>
    </div>
  </form>
{/if}

<style>
  p {
    margin: 0;
  }

  form {
    display: grid;
    gap: var(--space-3);
  }

  label {
    display: grid;
    gap: var(--space-1);
    font-size: var(--text-sm);
  }

  label span {
    color: var(--text-secondary);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }
</style>
