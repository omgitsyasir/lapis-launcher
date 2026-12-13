<script lang="ts">
  import { candidateArt } from '../../search-logic';
  import type { Candidate } from '../../search-types';
  import { search } from '../../stores/search.svelte';
  import Cover from '../library/Cover.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';

  /** Without a candidate the tile is a placeholder while results load. */
  let { candidate }: { candidate?: Candidate } = $props();
</script>

{#if candidate}
  <button type="button" class="tile" onclick={() => { search.commit(); search.openPreview(candidate); }}>
    <Card as="span" padded={false}>
      <Cover title={candidate.title} cover={candidateArt(candidate, 'cover')} />
      <span class="info">
        <span class="title">{candidate.title}</span>
        <span class="meta">
          {#if candidate.releaseYear}<span class="mono muted">{candidate.releaseYear}</span>{/if}
          {#if candidate.inLibrary}<Pill tone="installed">In library</Pill>{/if}
        </span>
      </span>
    </Card>
  </button>
{:else}
  <div class="tile skeleton" aria-hidden="true"></div>
{/if}

<style>
  .tile {
    display: block;
    width: 100%;
    border-radius: var(--radius-base);
    text-align: left;
  }

  button.tile:hover :global(.card) {
    border-color: var(--border-strong);
    background: var(--bg-hover);
  }

  .skeleton {
    aspect-ratio: 2 / 3.6;
    border: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    animation: pulse 1.2s ease-in-out infinite;
  }

  @keyframes pulse {
    50% {
      opacity: 0.5;
    }
  }

  .info {
    display: grid;
    gap: 0.375rem;
    padding: 0.5rem 0.625rem 0.625rem;
  }

  .title {
    display: -webkit-box;
    overflow: hidden;
    font-weight: 600;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-height: 1.25rem;
    font-size: 0.75rem;
  }
</style>
