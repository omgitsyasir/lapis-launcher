<script lang="ts">
  import Link from 'lucide-svelte/icons/link';
  import Plus from 'lucide-svelte/icons/plus';
  import Trash2 from 'lucide-svelte/icons/trash-2';
  import { api, toEngineError } from '../../api';
  import type { MediaDraft } from '../../edit-logic';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';

  type Props = {
    title: string;
    media: MediaDraft;
    /** What shows now, and what shows once the override is cleared. */
    current: string | null;
    provider: string | null;
  };

  let { title, media = $bindable(), current, provider }: Props = $props();

  let urlOpen = $state(false);
  let urlText = $state('');
  let error = $state<EngineError | null>(null);
  let size = $state<string | null>(null);
  let broken = $state(false);

  let shown = $derived(
    media.kind === 'file' ? media.preview : media.kind === 'url' ? media.url
      : media.kind === 'clear' ? provider : current,
  );

  $effect(() => {
    void shown;
    size = null;
    broken = false;
  });

  async function pick(): Promise<void> {
    error = null;
    try {
      const source = await api.pickImageFile();
      if (source) media = { kind: 'file', source, preview: api.assetUrl(source) };
    } catch (caught) {
      error = toEngineError(caught);
    }
  }

  function applyUrl(): void {
    const url = urlText.trim();
    if (url) media = { kind: 'url', url };
    urlOpen = false;
  }

  function loaded(event: Event): void {
    const { naturalWidth, naturalHeight } = event.currentTarget as HTMLImageElement;
    size = `${naturalWidth}×${naturalHeight}px`;
  }
</script>

<Card class="slot">
  <h3>{title}</h3>
  <div class="tools">
    <Button icon={Plus} title="Add from file" aria-label="Add {title} from file" onclick={() => void pick()} />
    <Button
      icon={Link}
      title="Set URL"
      aria-label="Set {title} URL"
      aria-expanded={urlOpen}
      onclick={() => (urlOpen = !urlOpen)}
    />
    <Button
      icon={Trash2}
      title="Clear"
      aria-label="Clear {title}"
      onclick={() => (media = { kind: 'clear' })}
    />
  </div>
  {#if urlOpen}
    <form class="url" onsubmit={(event) => { event.preventDefault(); applyUrl(); }}>
      <input type="text" bind:value={urlText} placeholder="https://…" aria-label="{title} URL" />
      <Button type="submit" size="sm">Use URL</Button>
    </form>
  {/if}
  {#if error}
    <p class="error" role="alert">{error.message} ({error.code})</p>
  {/if}
  <p class="muted size mono">{size ?? ' '}</p>
  <div class="preview">
    {#if shown && !broken}
      <img src={shown} alt="{title} preview" onload={loaded} onerror={() => (broken = true)} />
    {:else}
      <p class="muted">No image</p>
    {/if}
  </div>
</Card>

<style>
  :global(.slot) {
    display: grid;
    align-content: start;
    gap: 0.5rem;
  }

  h3 {
    padding-bottom: 0.375rem;
    border-bottom: 1px solid var(--border-subtle);
  }

  .tools,
  .url {
    display: flex;
    gap: 0.375rem;
  }

  .url input {
    flex: 1;
    min-width: 0;
  }

  .size {
    font-size: 0.8125rem;
  }

  .preview {
    display: grid;
    place-items: center;
    min-height: 6rem;
  }

  .preview img {
    max-height: 18rem;
    object-fit: contain;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
