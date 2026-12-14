<script lang="ts">
  import type { GameDetails, Trailer } from '../../media-types';
  import { prefs } from '../../stores/prefs.svelte';
  import Card from '../ui/Card.svelte';
  import Lightbox from './Lightbox.svelte';

  let { details }: { details: GameDetails } = $props();

  const HLS = 'application/vnd.apple.mpegurl';

  let open = $state<number | null>(null);
  /** The trailer that was clicked. */
  let playing = $state<Trailer | null>(null);

  // The local file if there is one, else the stream where allowed and playable.
  // Turning online trailers off also drops a stream that is already open.
  let shown = $derived.by((): { src: string | null; reason: string } => {
    const local = playing?.webm ?? playing?.mp4 ?? null;
    if (local) return { src: local, reason: '' };
    const reason = 'This trailer cannot play here.';
    if (!playing?.hls) return { src: null, reason };
    if (!prefs.values.onlineTrailers) {
      return { src: null, reason: 'Online trailers are turned off in settings.' };
    }
    const playable = document.createElement('video').canPlayType(HLS) !== '';
    return { src: playable ? playing.hls : null, reason };
  });
</script>

{#if details.trailers.length}
  <Card>
    <h2>Trailers</h2>
    {#if playing}
      {#if shown.src}
        <!-- svelte-ignore a11y_media_has_caption (store trailers come without captions) -->
        <video controls src={shown.src} aria-label={playing.name}></video>
      {:else}
        <p role="status">{playing.name}: {shown.reason}</p>
      {/if}
    {/if}
    <ul>
      {#each details.trailers as trailer}
        <li>
          <button type="button" onclick={() => (playing = trailer)}>
            {#if trailer.poster}
              <img src={trailer.poster} alt="" loading="lazy" />
            {/if}
            <span>{trailer.name}</span>
          </button>
        </li>
      {/each}
    </ul>
  </Card>
{/if}
{#if details.screenshots.length}
  <Card>
    <h2>Screenshots</h2>
    <ul>
      {#each details.screenshots as shot, index}
        <li>
          <button type="button" aria-label="Screenshot {index + 1}" onclick={() => (open = index)}>
            <img src={shot.thumb} alt="" loading="lazy" />
          </button>
        </li>
      {/each}
    </ul>
  </Card>
{/if}
{#if open !== null}
  <Lightbox shots={details.screenshots} start={open} onclose={() => (open = null)} />
{/if}

<style>
  h2 {
    margin-bottom: 0.5rem;
  }

  video {
    width: 100%;
    max-height: 24rem;
    margin-bottom: 0.75rem;
  }

  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(12rem, 1fr));
    gap: 0.75rem;
  }

  button {
    display: grid;
    gap: 0.25rem;
    width: 100%;
    border-radius: var(--radius-base);
    text-align: left;
  }

  img {
    width: 100%;
    aspect-ratio: 16 / 9;
    border-radius: var(--radius-base);
    object-fit: cover;
  }
</style>
