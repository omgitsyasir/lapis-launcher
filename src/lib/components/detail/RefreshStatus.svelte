<script lang="ts">
  import type { GameView } from '../../game';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import Notice from '../patterns/Notice.svelte';

  let { game }: { game: GameView } = $props();

  let progress = $derived(libraryEdit.refreshOf(game.id));
  let namespace = $derived(game.canonicalId.split(':')[0]);
</script>

<div aria-live="polite">
  {#if progress.status === 'running'}
    <p class="inline">
      <Pill tone="accent">Refreshing</Pill>
      <Button size="sm" onclick={() => void libraryEdit.cancelRefresh(game.id)}>Cancel</Button>
    </p>
  {:else if progress.status === 'done'}
    <p class="muted">
      Updated from {progress.provider}.
      {#if progress.skipped.length}Not written: {progress.skipped.join(', ')}.{/if}
    </p>
  {:else if progress.status === 'error'}
    {#if progress.error.code === 'metadata.noProvider' && namespace === 'local'}
      <Notice tone="error">
        Local games have no store to pull metadata from. Link a Steam AppID in Edit game &gt; Advanced,
        or edit the details by hand. ({progress.error.code})
      </Notice>
    {:else if progress.error.code === 'metadata.unsupported'}
      <Notice tone="error">
        The metadata provider for <span class="mono">{namespace}:</span> ids cannot refresh this game.
        Edit the details by hand instead. ({progress.error.code})
      </Notice>
    {:else if progress.error.code === 'metadata.noProvider'}
      <Notice tone="error">
        No metadata provider is installed and enabled for <span class="mono">{namespace}:</span> ids.
        Install one under Extensions, then try again. ({progress.error.code})
      </Notice>
    {:else}
      <Notice tone="error" error={progress.error} />
    {/if}
  {/if}
</div>

<style>
  .inline {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
