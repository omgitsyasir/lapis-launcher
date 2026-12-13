<script lang="ts">
  import { corsMode } from '../../image-url';

  type Props = { title: string; cover: string | null; header?: string | null; class?: string };

  let { title, cover, header = null, class: extra = '' }: Props = $props();

  let broken = $state<string[]>([]);
  // URLs that failed with `crossorigin` and are tried once without it.
  let retried = $state<string[]>([]);
  // The cover, then the header image, then the title as text.
  let source = $derived([cover, header].find((url) => url !== null && !broken.includes(url)));
</script>

{#if source}
  <!-- `crossorigin` matches the colour extraction, which reads the same URL. Remote CDNs
    rarely send CORS headers, so they load without it and extraction gives up quietly. -->
  <img
    class={['art', extra]}
    src={source}
    alt=""
    width="600"
    height="900"
    loading="lazy"
    crossorigin={retried.includes(source) ? undefined : corsMode(source)}
    onerror={() => {
      if (corsMode(source) && !retried.includes(source)) retried = [...retried, source];
      else broken = [...broken, source];
    }}
  />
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
