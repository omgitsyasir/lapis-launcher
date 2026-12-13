<script lang="ts">
  import Download from 'lucide-svelte/icons/download';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import Button from '../ui/Button.svelte';

  type Props = {
    gameId: string;
    canonicalId: string;
    dirty: boolean;
    saving: boolean;
    onsave: () => void;
    oncancel: () => void;
    ondownloaded: () => void;
  };

  let { gameId, canonicalId, dirty, saving, onsave, oncancel, ondownloaded }: Props = $props();

  let isSteam = $derived(canonicalId.startsWith('steam:'));
  let progress = $derived(libraryEdit.refreshOf(gameId));

  async function download(): Promise<void> {
    await libraryEdit.startRefresh(gameId, false);
    if (libraryEdit.refreshOf(gameId).status === 'done') ondownloaded();
  }
</script>

<footer>
  <div class="left">
    <Button
      icon={Download}
      disabled={!isSteam || progress.status === 'running'}
      title={isSteam ? undefined : 'Available after update'}
      onclick={() => void download()}
    >
      Download Metadata…
    </Button>
    <span class="note muted" role="status">
      {#if !isSteam}
        Metadata download for this game comes with the next update (search Steam and link it).
      {:else if progress.status === 'running'}
        Downloading metadata…
      {:else if progress.status === 'done'}
        Metadata updated from {progress.provider}.
      {:else if progress.status === 'error'}
        {progress.error.message} ({progress.error.code})
      {/if}
    </span>
  </div>
  <div class="right">
    <Button variant="primary" disabled={!dirty || saving} onclick={onsave}>
      {saving ? 'Saving…' : 'Save'}
    </Button>
    <Button onclick={oncancel}>Cancel</Button>
  </div>
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding-top: 0.75rem;
    border-top: 1px solid var(--border-subtle);
  }

  .left,
  .right {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .note {
    font-size: 0.8125rem;
  }
</style>
