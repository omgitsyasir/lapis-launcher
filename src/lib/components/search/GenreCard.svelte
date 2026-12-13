<script lang="ts">
  import { tintFor } from '../../search-logic';
  import type { DiscoveredTag } from '../../search-types';
  import { search } from '../../stores/search.svelte';

  let { tag }: { tag: DiscoveredTag } = $props();
</script>

<button
  type="button"
  class="card"
  style:--tag-tint="var(--tint-{tintFor(tag.id)})"
  aria-label={tag.name}
  onclick={() => void search.openTag(tag)}
>
  <span class="art" aria-hidden="true">
    {#each tag.artUrls.slice(0, 2) as url (url)}<img src={url} alt="" />{/each}
  </span>
  <span class="title"><span class="dot"></span>{tag.name}</span>
</button>

<style>
  .card {
    position: relative;
    display: flex;
    align-items: center;
    min-height: 4.5rem;
    overflow: hidden;
    padding: 0 1rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
    text-align: left;
  }

  .card:hover {
    border-color: var(--border-strong);
  }

  .art {
    position: absolute;
    inset: 0 0 0 auto;
    display: flex;
    width: 55%;
    mask-image: linear-gradient(to right, transparent, var(--bg-canvas) 70%);
  }

  .art img {
    flex: 1;
    min-width: 0;
    height: 100%;
    object-fit: cover;
    opacity: 0.8;
  }

  .title {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    font-weight: 600;
  }

  .dot {
    width: 0.625rem;
    height: 0.625rem;
    border-radius: 50%;
    background: var(--tag-tint);
  }
</style>
