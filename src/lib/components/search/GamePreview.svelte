<script lang="ts">
  import { candidateArt } from '../../search-logic';
  import { PROVIDER_MISSING } from '../../search-types';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import { search } from '../../stores/search.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';

  let dialog = $state<HTMLDialogElement>();
  let opener: HTMLElement | null = null;
  let preview = $derived(search.preview);
  let adding = $derived(!!preview && search.adding.includes(preview.canonicalId));
  let fetched = $derived(preview?.inLibrary ? libraryEdit.refreshOf(preview.inLibrary) : null);

  $effect(() => {
    if (!dialog) return;
    if (preview && !dialog.open) {
      opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      dialog.showModal();
    } else if (!preview && dialog.open) {
      dialog.close();
    }
  });

  function open(): void {
    const id = preview?.inLibrary;
    if (!id) return;
    dialog?.close();
    ui.go({ kind: 'game', id });
  }
</script>

<dialog
  bind:this={dialog}
  aria-label={preview?.title ?? 'Game preview'}
  onclose={() => {
    search.preview = null;
    opener?.focus();
  }}
>
  {#if preview}
    {@const wide = candidateArt(preview, 'wide')}
    {@const cover = candidateArt(preview, 'cover')}
    <div class="hero">
      {#if wide}<img class="wide" src={wide} alt="" />{/if}
      {#if cover}<img class="cover" src={cover} alt="" />{/if}
    </div>
    <div class="body">
      <h2>{preview.title}</h2>
      {#if preview.releaseYear}<span class="mono muted">{preview.releaseYear}</span>{/if}
      {#if preview.tags.length}
        <ul class="tags">
          {#each preview.tags.slice(0, 8) as tag (tag)}<li><Pill>{tag}</Pill></li>{/each}
        </ul>
      {/if}
      {#if preview.shortDescription}<p>{preview.shortDescription}</p>{/if}
      {#if search.addError}<p class="error" role="alert">{search.addError}</p>{/if}
      {#if preview.inLibrary && fetched?.status === 'running'}
        <p class="muted" role="status">Fetching details…</p>
      {:else if preview.inLibrary && fetched?.status === 'error'}
        {#if PROVIDER_MISSING.has(fetched.error.code)}
          <p class="muted" role="status">
            Details need the lapis-meta-steam extension. Install or enable it in Extensions.
          </p>
        {:else}
          <p class="error" role="alert">
            {fetched.error.message} <span class="mono muted">{fetched.error.code}</span>
            <Button size="sm" onclick={() => void libraryEdit.startRefresh(preview.inLibrary ?? '', false)}>
              Retry
            </Button>
          </p>
        {/if}
      {/if}
      <div class="actions">
        <Button variant="ghost" onclick={() => dialog?.close()}>Close</Button>
        {#if preview.inLibrary}
          <Pill tone="installed">In library</Pill>
          <Button variant="primary" onclick={open}>Open</Button>
        {:else}
          <Button variant="primary" disabled={adding} onclick={() => void search.add(preview)}>
            {adding ? 'Adding…' : 'Add to Library'}
          </Button>
        {/if}
      </div>
    </div>
  {/if}
</dialog>

<style>
  dialog {
    width: min(36rem, 100vw - 2rem);
    margin: auto;
    padding: 0;
    overflow: hidden;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  .hero {
    position: relative;
    height: 11rem;
    background: var(--bg-surface);
  }

  .wide {
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.55;
  }

  .cover {
    position: absolute;
    bottom: -1.5rem;
    left: 1.25rem;
    width: 5.5rem;
    aspect-ratio: 2 / 3;
    object-fit: cover;
    border: 1px solid var(--border-strong);
    border-radius: calc(var(--radius-base) * 0.75);
    box-shadow: 0 0.5rem 1.5rem var(--shadow-color);
  }

  .body {
    display: grid;
    gap: 0.75rem;
    padding: 2rem 1.25rem 1.25rem;
  }

  .body > :global(*) {
    margin: 0;
  }

  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
    padding: 0;
    list-style: none;
  }

  .error {
    color: var(--status-error);
  }

  .actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 0.5rem;
  }
</style>
