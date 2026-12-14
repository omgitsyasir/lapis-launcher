<script lang="ts">
  import ChevronLeft from 'lucide-svelte/icons/chevron-left';
  import ChevronRight from 'lucide-svelte/icons/chevron-right';
  import Play from 'lucide-svelte/icons/play';
  import type { MediaItem } from '../../carousel-logic';
  import Button from '../ui/Button.svelte';

  type Props = {
    items: MediaItem[];
    index: number;
    unplayable: ReadonlySet<string>;
    onselect: (index: number) => void;
    onstep: (delta: number) => void;
  };

  let { items, index, unplayable, onselect, onstep }: Props = $props();

  let list = $state<HTMLElement>();

  // Keep the chosen thumbnail in view without moving the page.
  $effect(() => {
    const active = list?.children[index];
    if (active instanceof HTMLElement) active.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  });
</script>

<div class="strip">
  <Button variant="ghost" size="sm" icon={ChevronLeft} aria-label="Previous media" onclick={() => onstep(-1)} />
  <ul bind:this={list}>
    {#each items as item, at (item.key)}
      {@const poster = item.kind === 'trailer' ? item.trailer.poster : item.shot.thumb}
      {@const label = item.kind === 'trailer' ? `Trailer: ${item.trailer.name}` : `Screenshot ${at + 1}`}
      <li>
        <button
          type="button"
          class={['thumb', at === index && 'active']}
          aria-label={label}
          aria-current={at === index}
          onclick={() => onselect(at)}
        >
          {#if poster}
            <img src={poster} alt="" loading="lazy" />
          {/if}
          {#if item.kind === 'trailer'}
            <span class="glyph"><Play size="1rem" strokeWidth={1.5} aria-hidden="true" /></span>
            {#if unplayable.has(item.key)}
              <span class="badge">Unplayable</span>
            {/if}
          {/if}
        </button>
      </li>
    {/each}
  </ul>
  <Button variant="ghost" size="sm" icon={ChevronRight} aria-label="Next media" onclick={() => onstep(1)} />
</div>

<style>
  .strip {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    margin-top: 0.5rem;
  }

  ul {
    display: flex;
    flex: 1;
    gap: 0.5rem;
    min-width: 0;
    padding: 0.25rem;
    overflow-x: auto;
    scrollbar-width: none;
  }

  li {
    flex-shrink: 0;
  }

  .thumb {
    position: relative;
    display: block;
    width: 7.5rem;
    aspect-ratio: 16 / 9;
    overflow: hidden;
    background: var(--bg-canvas);
    border-radius: calc(var(--radius-base) * 0.75);
    outline: 2px solid transparent;
    outline-offset: 1px;
  }

  .active {
    outline-color: var(--accent);
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .glyph {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: var(--text-primary);
  }

  .glyph :global(svg) {
    padding: 0.25rem;
    box-sizing: content-box;
    border-radius: 999px;
    background: var(--scrim);
  }

  .badge {
    position: absolute;
    right: 0.25rem;
    bottom: 0.25rem;
    padding: 0 0.375rem;
    border-radius: 999px;
    background: var(--bg-elevated);
    color: var(--text-muted);
    font-size: 0.6875rem;
  }
</style>
