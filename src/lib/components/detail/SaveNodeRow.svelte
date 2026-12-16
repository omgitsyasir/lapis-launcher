<script lang="ts">
  import type { NodeView } from '../../save-history-logic';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import ProgressBar from '../patterns/ProgressBar.svelte';

  type Props = {
    view: NodeView;
    /** The game runs or is busy: nothing can be restored. */
    blocked: boolean;
    /** 0..1 while its files are fetched from the other device, else null. */
    progress: number | null;
    onrestore: () => void;
    ondownload: () => void;
  };

  let { view, blocked, progress, onrestore, ondownload }: Props = $props();

  /** The restore is waiting for a second click. */
  let confirming = $state(false);

  const facts = $derived(
    [view.device, view.playtime ? `${view.playtime} played` : null, view.size].filter(Boolean).join(' · '),
  );
</script>

<li class="node">
  <div class="row">
    <div class="text">
      <p><span class="mono">{view.time}</span> · {facts}</p>
      {#if view.note}<p class="hint">{view.note}</p>{/if}
    </div>
    {#each view.chips as chip (chip.text)}
      <Pill tone={chip.tone}>{chip.text}</Pill>
    {/each}
    {#if progress === null && !confirming}
      {#if view.needsFetch}
        <Button size="sm" onclick={ondownload}>Download</Button>
      {/if}
      <Button size="sm" disabled={blocked} onclick={() => (confirming = true)}>Restore</Button>
    {/if}
  </div>
  {#if progress !== null}
    <ProgressBar value={progress} label="Fetching the save from {view.device}" />
  {/if}
  {#if confirming && progress === null}
    <div class="row" role="group" aria-label="Confirm restore">
      <p class="text">
        {view.needsFetch ? 'Fetch this save from its device, then restore it?' : 'Restore this save?'}
        Your current saves are kept as a new snapshot first.
      </p>
      <Button
        size="sm"
        variant="primary"
        disabled={blocked}
        onclick={() => {
          confirming = false;
          onrestore();
        }}
      >
        Confirm restore
      </Button>
      <Button size="sm" onclick={() => (confirming = false)}>Cancel</Button>
    </div>
  {/if}
</li>

<style>
  .node {
    padding: var(--space-3) var(--space-4);
    border-top: 1px solid var(--border-subtle);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .row + .row,
  .row + :global(.bar) {
    margin-top: var(--space-2);
  }

  .text {
    flex: 1 1 10rem;
  }
</style>
