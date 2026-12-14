<script lang="ts">
  import Download from 'lucide-svelte/icons/download';
  import { isLinkedToSteam } from '../../metadata-match';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import Button from '../ui/Button.svelte';
  import MetadataDownloadDialog from './MetadataDownloadDialog.svelte';
  import SteamMatchDialog from './SteamMatchDialog.svelte';

  type Props = {
    gameId: string;
    canonicalId: string;
    title: string;
    dirty: boolean;
    saving: boolean;
    /** Why Save is blocked, shown beside it. */
    problem?: string | null;
    onsave: () => void;
    oncancel: () => void;
    ondownloaded: () => void;
  };

  let { gameId, canonicalId, title, dirty, saving, problem = null, onsave, oncancel, ondownloaded }: Props = $props();

  let metadata = $state<{ show: () => void }>();
  let steamMatch = $state<{ show: () => void }>();

  let isSteam = $derived(isLinkedToSteam(canonicalId));
  let progress = $derived(libraryEdit.refreshOf(gameId));
</script>

<footer>
  <div class="left">
    <Button
      icon={Download}
      disabled={progress.status === 'running'}
      onclick={() => (isSteam ? metadata?.show() : steamMatch?.show())}
    >
      Download Metadata…
    </Button>
    <span class="note muted" role="status">
      {#if progress.status === 'running'}
        Downloading metadata…
      {:else if progress.status === 'done'}
        Metadata updated from {progress.provider}.
      {:else if progress.status === 'error'}
        {progress.error.message} ({progress.error.code})
      {/if}
    </span>
  </div>
  <div class="right">
    {#if problem}<span class="note problem" role="alert">{problem}</span>{/if}
    <Button variant="primary" disabled={!dirty || saving || problem !== null} onclick={onsave}>
      {saving ? 'Saving…' : 'Save'}
    </Button>
    <Button onclick={oncancel}>Cancel</Button>
  </div>
</footer>
{#if isSteam}
  <MetadataDownloadDialog bind:this={metadata} {gameId} ondone={ondownloaded} />
{:else}
  <SteamMatchDialog bind:this={steamMatch} {gameId} {title} ondone={ondownloaded} />
{/if}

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

  .problem {
    color: var(--status-error);
  }
</style>
