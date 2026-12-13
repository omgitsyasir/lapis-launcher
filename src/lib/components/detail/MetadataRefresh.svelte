<script lang="ts">
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import type { GameView } from '../../game';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import Toggle from '../ui/Toggle.svelte';

  let { game }: { game: GameView } = $props();

  let replace = $state(false);
  let progress = $derived(libraryEdit.refreshOf(game.id));
  let namespace = $derived(game.canonicalId.split(':')[0]);
</script>

<Card>
  <div class="head">
    <h2>Metadata</h2>
    {#if progress.status === 'running'}
      <span class="inline">
        <Pill tone="accent">Refreshing</Pill>
        <Button size="sm" onclick={() => void libraryEdit.cancelRefresh(game.id)}>Cancel</Button>
      </span>
    {:else}
      <Button size="sm" icon={RefreshCw} onclick={() => void libraryEdit.startRefresh(game.id, replace)}>
        Refresh metadata
      </Button>
    {/if}
  </div>
  <label class="inline">
    <Toggle label="Replace existing" checked={replace} onchange={(checked) => (replace = checked)} />
    Replace existing values (off: only fill what is empty)
  </label>
  <div aria-live="polite">
    {#if progress.status === 'done'}
      <p class="muted">
        Updated from {progress.provider}.
        {#if progress.skipped.length}Not written: {progress.skipped.join(', ')}.{/if}
      </p>
    {:else if progress.status === 'error'}
      <p class="error" role="alert">
        {#if progress.error.code === 'metadata.noProvider' && namespace === 'local'}
          Local games have no store to pull metadata from. Link a Steam AppID in Edit game &gt; Advanced,
          or edit the details by hand.
        {:else if progress.error.code === 'metadata.unsupported'}
          The metadata provider for <span class="mono">{namespace}:</span> ids cannot refresh this game.
          Edit the details by hand instead.
        {:else if progress.error.code === 'metadata.noProvider'}
          No metadata provider is installed and enabled for <span class="mono">{namespace}:</span> ids.
          Install one under Extensions, then try again.
        {:else}
          {progress.error.message}
        {/if}
        ({progress.error.code})
      </p>
    {/if}
  </div>
</Card>

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    margin-bottom: 0.5rem;
  }

  .inline {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
  }

  .error {
    margin-top: 0.5rem;
    color: var(--status-error);
  }
</style>
