<script lang="ts">
  import Download from 'lucide-svelte/icons/download';
  import Lightbulb from 'lucide-svelte/icons/lightbulb';
  import { isLinkedToSteam } from '../../metadata-match';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import type { RuleDraft } from '../../suggestion-logic';
  import Button from '../ui/Button.svelte';
  import MetadataDownloadDialog from './MetadataDownloadDialog.svelte';
  import SteamMatchDialog from './SteamMatchDialog.svelte';
  import SuggestionsDialog from './SuggestionsDialog.svelte';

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
    /** The draft's rules; the Suggestions dialog adds to them. */
    rules: RuleDraft;
  };

  let {
    gameId, canonicalId, title, dirty, saving, problem = null, onsave, oncancel, ondownloaded, rules,
  }: Props = $props();

  let suggestions = $state<{ show: () => void }>();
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
      Download metadata…
    </Button>
    <Button icon={Lightbulb} onclick={() => suggestions?.show()}>Suggestions…</Button>
    <span class="hint" role="status">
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
    <Button variant="ghost" onclick={oncancel}>Cancel</Button>
    <Button variant="primary" disabled={!dirty || saving || problem !== null} onclick={onsave}>
      {saving ? 'Saving…' : 'Save'}
    </Button>
  </div>
</footer>
<SuggestionsDialog bind:this={suggestions} {gameId} {rules} />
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
    gap: var(--space-4);
    padding-top: var(--space-3);
    border-top: 1px solid var(--border-subtle);
  }

  .left,
  .right {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .note {
    font-size: var(--text-sm);
  }

  .problem {
    color: var(--status-error);
  }
</style>
