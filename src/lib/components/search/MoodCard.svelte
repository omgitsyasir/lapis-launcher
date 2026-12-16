<script lang="ts">
  import { tintFor } from '../../search-logic';
  import type { DiscoveredTag } from '../../search-types';
  import { search } from '../../stores/search.svelte';

  let { tag }: { tag: DiscoveredTag } = $props();

  // The card's label replaces its text for a screen reader, so the count has to be in it.
  let label = $derived(
    tag.gameCount === null ? tag.name : `${tag.name}, ${tag.gameCount.toLocaleString()} ${tag.gameCount === 1 ? 'game' : 'games'}`,
  );
</script>

<button
  type="button"
  class="card"
  style:--tag-tint="var(--tint-{tintFor(tag.id)})"
  aria-label={label}
  onclick={() => void search.openTag(tag)}
>
  <span class="text">
    <span class="title">{tag.name}</span>
    <span class="bar"></span>
    {#if tag.gameCount !== null}
      <span class="count mono muted">{tag.gameCount.toLocaleString()}</span>
    {/if}
  </span>
  {#if tag.artUrls[1]}<img class="disc back" src={tag.artUrls[1]} alt="" />{/if}
  {#if tag.artUrls[0]}
    <span class="disc front">
      <img src={tag.artUrls[0]} alt="" />
      <span class="hole"></span>
    </span>
  {/if}
</button>

<style>
  .card {
    position: relative;
    display: block;
    min-height: 7.5rem;
    overflow: hidden;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
    text-align: left;
  }

  .card:hover {
    border-color: var(--border-strong);
    background: var(--bg-hover);
  }

  .text {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 0.75rem;
    height: 100%;
    min-height: 7.5rem;
    padding: 1rem;
  }

  .title {
    max-width: 60%;
    font-family: var(--font-heading);
    font-size: 1.0625rem;
    font-weight: 700;
  }

  .bar {
    width: 2.5rem;
    height: 0.375rem;
    border-radius: 999px;
    background: var(--tag-tint);
  }

  .count {
    position: absolute;
    bottom: 1rem;
    left: 4.5rem;
    font-size: 0.75rem;
  }

  .disc {
    position: absolute;
    top: 50%;
    right: 0.75rem;
    transform: translateY(-50%);
    width: 5.75rem;
    height: 5.75rem;
    overflow: hidden;
    border-radius: 50%;
  }

  .disc.back {
    right: 4.75rem;
    top: 50%;
    width: 4rem;
    height: 4rem;
    object-fit: cover;
    opacity: 0.55;
  }

  .front img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .hole {
    position: absolute;
    inset: 0;
    margin: auto;
    width: 1.125rem;
    height: 1.125rem;
    border-radius: 50%;
    background: var(--bg-canvas);
  }
</style>
