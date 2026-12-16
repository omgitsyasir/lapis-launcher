<script lang="ts">
  import ChevronDown from 'lucide-svelte/icons/chevron-down';
  import ChevronUp from 'lucide-svelte/icons/chevron-up';
  import Link from 'lucide-svelte/icons/link';
  import Plus from 'lucide-svelte/icons/plus';
  import Trash2 from 'lucide-svelte/icons/trash-2';
  import { api, toEngineError } from '../../api';
  import { userLoadable } from '../../image-url';
  import {
    canAddShot, customize, moveItem, removeItem, shotProblem, type ShotDraft,
  } from '../../media-edit';
  import type { EngineError } from '../../types';
  import { MAX_SCREENSHOTS, type EffectiveDetails } from '../../user-types';
  import Button from '../ui/Button.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Card from '../ui/Card.svelte';

  type Props = { shots: ShotDraft[] | null; effective: EffectiveDetails };

  let { shots = $bindable(), effective }: Props = $props();

  let urlOpen = $state(false);
  let urlText = $state('');
  let error = $state<EngineError | null>(null);
  let note = $state<string | null>(null);

  let count = $derived(shots?.length ?? effective.screenshots.length);

  function start(): void {
    const { list, dropped } = customize(effective).screenshots;
    shots = list;
    note = dropped ? `${dropped} screenshot${dropped === 1 ? '' : 's'} could not be copied and were left out.` : null;
  }

  async function addFile(): Promise<void> {
    error = null;
    try {
      const source = await api.pickImageFile();
      if (source && shots) {
        shots = [...shots, { full: { kind: 'file', source }, thumb: null, preview: api.assetUrl(source) }];
      }
    } catch (caught) {
      error = toEngineError(caught);
    }
  }

  function addUrl(): void {
    const url = urlText.trim();
    if (url && shots) shots = [...shots, { full: { kind: 'url', url }, thumb: null, preview: url }];
    urlText = '';
    urlOpen = false;
  }
</script>

<Card class="media-list">
  <div class="head">
    <h3>Screenshots</h3>
    <span class="muted mono">{count} / {MAX_SCREENSHOTS}</span>
  </div>
  {#if shots === null}
    <p class="hint">Showing the provider's screenshots ({count}).</p>
    <div><Button onclick={start}>Customize list</Button></div>
  {:else}
    <ul>
      {#each shots as shot, i (i)}
        {@const problem = shotProblem(shot)}
        <li>
          <div class="thumb">
            {#if userLoadable(shot.preview)}
              <img src={shot.preview} alt="Screenshot {i + 1}" />
            {:else}
              <span class="muted">No preview</span>
            {/if}
          </div>
          <div class="info">
            <span class="mono">{shot.full.kind === 'url' ? shot.full.url : shot.full.kind === 'file' ? shot.full.source : shot.full.kind === 'stored' ? shot.full.path : ''}</span>
            {#if problem}<Notice tone="error">{problem}</Notice>{/if}
          </div>
          <div class="tools">
            <Button size="sm" icon={ChevronUp} aria-label="Move screenshot {i + 1} up" disabled={i === 0} onclick={() => (shots = moveItem(shots ?? [], i, -1))} />
            <Button size="sm" icon={ChevronDown} aria-label="Move screenshot {i + 1} down" disabled={i === shots.length - 1} onclick={() => (shots = moveItem(shots ?? [], i, 1))} />
            <Button size="sm" icon={Trash2} aria-label="Remove screenshot {i + 1}" onclick={() => (shots = removeItem(shots ?? [], i))} />
          </div>
        </li>
      {/each}
    </ul>
    <div class="add">
      <Button icon={Plus} disabled={!canAddShot(shots)} onclick={() => void addFile()}>Add from file</Button>
      <Button icon={Link} disabled={!canAddShot(shots)} aria-expanded={urlOpen} onclick={() => (urlOpen = !urlOpen)}>Add from URL</Button>
      <Button variant="ghost" onclick={() => ((shots = null), (note = null))}>Reset to provider</Button>
    </div>
    {#if !canAddShot(shots)}<p class="hint">The list is full ({MAX_SCREENSHOTS} screenshots).</p>{/if}
    {#if urlOpen}
      <form class="url" onsubmit={(event) => { event.preventDefault(); addUrl(); }}>
        <input type="text" bind:value={urlText} placeholder="https://…" aria-label="Screenshot URL" />
        <Button type="submit" size="sm">Use URL</Button>
      </form>
    {/if}
  {/if}
  {#if note}<Notice tone="info">{note}</Notice>{/if}
  {#if error}<Notice tone="error" {error} />{/if}
</Card>

<style>
  :global(.media-list) {
    display: grid;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }

  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding-bottom: var(--space-2);
    border-bottom: 1px solid var(--border-subtle);
  }

  ul {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 6rem minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-3);
  }

  .thumb {
    display: grid;
    place-items: center;
    height: 3.5rem;
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.5);
    overflow: hidden;
  }

  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .info {
    display: grid;
    min-width: 0;
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .tools,
  .add,
  .url {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .url input {
    flex: 1;
    min-width: 0;
  }
</style>
