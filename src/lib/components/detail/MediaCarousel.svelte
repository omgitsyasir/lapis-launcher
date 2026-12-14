<script lang="ts">
  import { SvelteSet } from 'svelte/reactivity';
  import Play from 'lucide-svelte/icons/play';
  import Volume2 from 'lucide-svelte/icons/volume-2';
  import VolumeX from 'lucide-svelte/icons/volume-x';
  import { mediaItems, nextPlayable, step, trailerSources } from '../../carousel-logic';
  import type { GameDetails } from '../../media-types';
  import { prefs } from '../../stores/prefs.svelte';
  import Button from '../ui/Button.svelte';
  import CarouselStrip from './CarouselStrip.svelte';
  import Lightbox from './Lightbox.svelte';

  let { details }: { details: GameDetails } = $props();

  const canHls = document.createElement('video').canPlayType('application/vnd.apple.mpegurl') !== '';

  let items = $derived(mediaItems(details));
  let index = $state(0);
  let current = $derived(items[Math.min(index, items.length - 1)]);
  let unplayable = new SvelteSet<string>();
  let video = $state<HTMLVideoElement>();
  let muted = $state(true);
  let started = $state(false);
  let lightbox = $state<number | null>(null);

  let sources = $derived(
    current?.kind === 'trailer'
      ? trailerSources(current.trailer, { online: prefs.values.onlineTrailers, canHls })
      : [],
  );

  function select(next: number): void {
    video?.pause();
    started = false;
    index = next;
  }

  function fail(key: string): void {
    unplayable.add(key);
    if (current?.key === key) select(nextPlayable(items, index, unplayable));
  }

  // A trailer with nothing to play is as unplayable as one that errors.
  $effect(() => {
    if (current?.kind === 'trailer' && !sources.length) fail(current.key);
  });

  function play(): void {
    started = true;
    void video?.play().catch(() => current && fail(current.key));
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.target instanceof HTMLVideoElement) return;
    const delta = event.key === 'ArrowLeft' ? -1 : event.key === 'ArrowRight' ? 1 : 0;
    if (!delta) return;
    event.preventDefault();
    select(step(index, delta, items.length));
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_no_noninteractive_tabindex (arrow keys step the media) -->
<section
  class="carousel"
  aria-roledescription="carousel"
  aria-label="Media"
  tabindex="0"
  {onkeydown}
>
  <div class="viewer">
    {#if current?.kind === 'screenshot'}
      <button
        type="button"
        class="shot"
        aria-label="Open screenshot full size"
        onclick={() => (lightbox = index - details.trailers.length)}
      >
        <img src={current.shot.full} alt="Screenshot" />
      </button>
    {:else if current?.kind === 'trailer'}
      {#key current.key}
        <!-- svelte-ignore a11y_media_has_caption (store trailers come without captions) -->
        <video
          bind:this={video}
          bind:muted
          controls={started}
          playsinline
          preload="metadata"
          poster={current.trailer.poster ?? undefined}
          aria-label={current.trailer.name}
          onerror={() => current && fail(current.key)}
        >
          {#each sources as source, at (source.src)}
            <source
              src={source.src}
              type={source.type}
              onerror={() => at === sources.length - 1 && current && fail(current.key)}
            />
          {/each}
        </video>
      {/key}
      {#if !started}
        <button type="button" class="play" aria-label="Play trailer" onclick={play}>
          <Play size="1.5rem" strokeWidth={1.5} aria-hidden="true" />
        </button>
      {/if}
      <div class="mute">
        <Button
          size="sm"
          icon={muted ? VolumeX : Volume2}
          aria-label={muted ? 'Unmute' : 'Mute'}
          aria-pressed={!muted}
          onclick={() => (muted = !muted)}
        />
      </div>
    {/if}
  </div>
  <CarouselStrip
    {items}
    {index}
    {unplayable}
    onselect={select}
    onstep={(delta) => select(step(index, delta, items.length))}
  />
</section>
{#if lightbox !== null}
  <Lightbox shots={details.screenshots} start={lightbox} onclose={() => (lightbox = null)} />
{/if}

<style>
  .carousel {
    min-width: 0;
    border-radius: var(--radius-base);
  }

  .viewer {
    position: relative;
    aspect-ratio: 16 / 9;
    overflow: hidden;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  video,
  img,
  .shot {
    width: 100%;
    height: 100%;
  }

  video,
  img {
    display: block;
    object-fit: contain;
  }

  .shot {
    display: block;
    cursor: zoom-in;
  }

  .play {
    position: absolute;
    top: 50%;
    left: 50%;
    display: grid;
    place-items: center;
    width: 3.5rem;
    height: 3.5rem;
    transform: translate(-50%, -50%);
    border-radius: 999px;
    background: var(--accent);
    color: var(--accent-fg);
  }

  .mute {
    position: absolute;
    top: 0.5rem;
    right: 0.5rem;
  }
</style>
