<script lang="ts">
  import ChevronDown from 'lucide-svelte/icons/chevron-down';
  import ChevronUp from 'lucide-svelte/icons/chevron-up';
  import Link from 'lucide-svelte/icons/link';
  import Plus from 'lucide-svelte/icons/plus';
  import Trash2 from 'lucide-svelte/icons/trash-2';
  import { api, toEngineError } from '../../api';
  import { userLoadable } from '../../image-url';
  import { trailerProblem, type TrailerDraft } from '../../media-edit';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';

  type Props = {
    trailer: TrailerDraft;
    index: number;
    count: number;
    onmove: (delta: -1 | 1) => void;
    onremove: () => void;
  };

  let { trailer = $bindable(), index, count, onmove, onremove }: Props = $props();

  let urlOpen = $state(false);
  let urlText = $state('');
  let error = $state<EngineError | null>(null);
  let problem = $derived(trailerProblem(trailer));
  const n = $derived(index + 1);

  async function pickPoster(): Promise<void> {
    error = null;
    try {
      const source = await api.pickImageFile();
      if (source) {
        trailer.poster = { kind: 'file', source };
        trailer.posterPreview = api.assetUrl(source);
      }
    } catch (caught) {
      error = toEngineError(caught);
    }
  }

  function posterUrl(): void {
    const url = urlText.trim();
    if (url) {
      trailer.poster = { kind: 'url', url };
      trailer.posterPreview = url;
    }
    urlOpen = false;
  }
</script>

<li class="trailer">
  <div class="fields">
    <label>
      Name
      <input type="text" bind:value={trailer.name} aria-label="Trailer {n} name" />
    </label>
    <label>
      WebM URL
      <input type="url" class="mono" bind:value={trailer.webm} aria-label="Trailer {n} WebM URL" />
    </label>
    <label>
      MP4 URL
      <input type="url" class="mono" bind:value={trailer.mp4} aria-label="Trailer {n} MP4 URL" />
    </label>
    <label>
      HLS URL
      <input type="url" class="mono" bind:value={trailer.hls} aria-label="Trailer {n} HLS URL" />
    </label>
  </div>
  <div class="poster">
    <div class="thumb">
      {#if trailer.poster && userLoadable(trailer.posterPreview)}
        <img src={trailer.posterPreview} alt="Trailer {n} poster" />
      {:else}
        <span class="muted">No poster</span>
      {/if}
    </div>
    <Button size="sm" icon={Plus} title="Poster from file" aria-label="Set trailer {n} poster from file" onclick={() => void pickPoster()} />
    <Button size="sm" icon={Link} title="Poster URL" aria-label="Set trailer {n} poster URL" aria-expanded={urlOpen} onclick={() => (urlOpen = !urlOpen)} />
    <Button
      size="sm"
      icon={Trash2}
      title="Clear poster"
      aria-label="Clear trailer {n} poster"
      disabled={!trailer.poster}
      onclick={() => ((trailer.poster = null), (trailer.posterPreview = null))}
    />
  </div>
  {#if urlOpen}
    <form class="url" onsubmit={(event) => { event.preventDefault(); posterUrl(); }}>
      <input type="text" bind:value={urlText} placeholder="https://…" aria-label="Trailer {n} poster address" />
      <Button type="submit" size="sm">Use URL</Button>
    </form>
  {/if}
  {#if problem}<p class="error" role="alert">{problem}</p>{/if}
  {#if error}<p class="error" role="alert">{error.message} ({error.code})</p>{/if}
  <div class="tools">
    <Button size="sm" icon={ChevronUp} aria-label="Move trailer {n} up" disabled={index === 0} onclick={() => onmove(-1)} />
    <Button size="sm" icon={ChevronDown} aria-label="Move trailer {n} down" disabled={index === count - 1} onclick={() => onmove(1)} />
    <Button size="sm" icon={Trash2} aria-label="Remove trailer {n}" onclick={onremove} />
  </div>
</li>

<style>
  .trailer {
    display: grid;
    gap: 0.5rem;
    padding: 0.625rem 0;
    border-top: 1px solid var(--border-subtle);
    list-style: none;
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    gap: 0.5rem;
  }

  label {
    display: grid;
    gap: 0.25rem;
    font-size: 0.8125rem;
  }

  .poster,
  .tools,
  .url {
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  .url input {
    flex: 1;
    min-width: 0;
  }

  .thumb {
    display: grid;
    place-items: center;
    width: 6rem;
    height: 3.5rem;
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.5);
    overflow: hidden;
    font-size: 0.8125rem;
  }

  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
