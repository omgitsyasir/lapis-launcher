<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import {
    blankTrailer, canAddTrailer, customize, moveItem, removeItem, type TrailerDraft,
  } from '../../media-edit';
  import { MAX_TRAILERS, type EffectiveDetails } from '../../user-types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import TrailerRow from './TrailerRow.svelte';

  type Props = { trailers: TrailerDraft[] | null; effective: EffectiveDetails };

  let { trailers = $bindable(), effective }: Props = $props();

  let count = $derived(trailers?.length ?? effective.trailers.length);
</script>

<Card class="media-list">
  <div class="head">
    <h3>Trailers</h3>
    <span class="muted mono">{count} / {MAX_TRAILERS}</span>
  </div>
  {#if trailers === null}
    <p class="hint">Showing the provider's trailers ({count}).</p>
    <div><Button onclick={() => (trailers = customize(effective).trailers.list)}>Customize list</Button></div>
  {:else}
    <ul>
      {#each trailers as _, i (i)}
        <TrailerRow
          bind:trailer={trailers[i]!}
          index={i}
          count={trailers.length}
          onmove={(delta) => (trailers = moveItem(trailers ?? [], i, delta))}
          onremove={() => (trailers = removeItem(trailers ?? [], i))}
        />
      {/each}
    </ul>
    <div class="add">
      <Button icon={Plus} disabled={!canAddTrailer(trailers)} onclick={() => (trailers = [...(trailers ?? []), blankTrailer()])}>
        Add trailer
      </Button>
      <Button variant="ghost" onclick={() => (trailers = null)}>Reset to provider</Button>
    </div>
    {#if !canAddTrailer(trailers)}<p class="hint">The list is full ({MAX_TRAILERS} trailers).</p>{/if}
  {/if}
</Card>

<style>
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding-bottom: var(--space-2);
    border-bottom: 1px solid var(--border-subtle);
  }

  ul {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .add {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
