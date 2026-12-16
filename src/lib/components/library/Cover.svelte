<script lang="ts">
  import { corsMode } from '../../image-url';
  import Skeleton from '../patterns/Skeleton.svelte';

  type Props = {
    title: string;
    cover: string | null;
    header?: string | null;
    class?: string;
    /** Show a sheen placeholder until the image has loaded (library cards). */
    skeleton?: boolean;
  };

  let { title, cover, header = null, class: extra = '', skeleton = false }: Props = $props();

  let broken = $state<string[]>([]);
  // URLs that failed with `crossorigin` and are tried once without it.
  let retried = $state<string[]>([]);
  // The cover, then the header image, then the title as text.
  let source = $derived([cover, header].find((url) => url !== null && !broken.includes(url)));
  // The source that has finished loading; a new source shows the placeholder again.
  let loadedUrl = $state<string | null>(null);
  let image = $state<HTMLImageElement>();
  let pending = $derived(skeleton && !!source && loadedUrl !== source);

  // A cached image can finish before the handler is attached.
  $effect(() => {
    if (skeleton && image?.complete && image.naturalWidth > 0) loadedUrl = source ?? null;
  });
</script>

{#snippet picture(url: string)}
  <!-- `crossorigin` matches the colour extraction, which reads the same URL. Remote CDNs
    rarely send CORS headers, so they load without it and extraction gives up quietly. -->
  <img
    bind:this={image}
    class={['art', extra, skeleton && 'fade', pending && 'waiting']}
    src={url}
    alt=""
    width="600"
    height="900"
    loading="lazy"
    crossorigin={retried.includes(url) ? undefined : corsMode(url)}
    onload={() => (loadedUrl = url)}
    onerror={() => {
      if (corsMode(url) && !retried.includes(url)) retried = [...retried, url];
      else broken = [...broken, url];
    }}
  />
{/snippet}

{#if source && skeleton}
  <span class="frame">
    {@render picture(source)}
    {#if pending}<span class="shade"><Skeleton width="100%" height="100%" radius="0" /></span>{/if}
  </span>
{:else if source}
  {@render picture(source)}
{:else}
  <span class={['art', 'placeholder', extra]} aria-hidden="true">
    <span class="name">{title}</span>
  </span>
{/if}

<style>
  .art {
    display: block;
    width: 100%;
    height: auto;
    aspect-ratio: 2 / 3;
    object-fit: cover;
  }

  .frame {
    position: relative;
    display: block;
  }

  .shade {
    position: absolute;
    inset: 0;
  }

  .fade {
    transition: opacity var(--motion-base) var(--ease-standard);
  }

  .waiting {
    opacity: 0;
  }

  .placeholder {
    display: grid;
    place-items: center;
    padding: 0.5rem;
    overflow: hidden;
    background: var(--bg-active);
    color: var(--text-secondary);
    font-family: var(--font-heading);
    font-weight: 600;
    text-align: center;
  }

  .name {
    max-width: 100%;
    overflow-wrap: anywhere;
  }
</style>
