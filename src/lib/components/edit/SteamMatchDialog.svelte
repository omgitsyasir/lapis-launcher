<script lang="ts">
  import { tick } from 'svelte';
  import { api, toEngineError } from '../../api';
  import { pickBlock } from '../../metadata-match';
  import { PROVIDER_MISSING, type Candidate } from '../../search-types';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import { library } from '../../stores/library.svelte';
  import { friendly, hasFriendly } from '../../play-errors';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import MatchResults from './MatchResults.svelte';

  type Props = { gameId: string; title: string; ondone: () => void };

  let { gameId, title, ondone }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let opener: HTMLElement | null = null;
  let query = $state('');
  let input = $state<HTMLInputElement>();
  let searched = $state('');
  let results = $state<Candidate[] | null>(null);
  let busy = $state<'searching' | 'linking' | null>(null);
  let error = $state<EngineError | null>(null);

  let current = $derived(library.find(gameId));
  let live = $derived(current?.state === 'Running' || current?.state === 'Suspended');

  export function show(): void {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    query = title;
    results = null;
    error = null;
    busy = null;
    dialog?.showModal();
    void tick().then(() => {
      input?.focus();
      input?.select();
    });
  }

  // A cleared or edited query drops the last search's results and its no-results line.
  $effect(() => {
    if (query.trim() !== searched && busy === null) results = null;
  });

  async function search(): Promise<void> {
    if (!query.trim() || busy) return;
    busy = 'searching';
    error = null;
    results = null;
    searched = query.trim();
    try {
      results = (await api.searchGames(searched, 10)).candidates;
    } catch (caught) {
      results = null;
      error = toEngineError(caught);
    } finally {
      busy = null;
    }
  }

  async function pick(candidate: Candidate): Promise<void> {
    busy = 'linking';
    error = null;
    try {
      await api.relinkGame(gameId, candidate.canonicalId);
      await library.refresh(gameId);
      // The new id's details replace the old ones; the engine keeps the player's own edits.
      await libraryEdit.startRefresh(gameId, true);
      dialog?.close();
      ondone();
    } catch (caught) {
      error = toEngineError(caught);
    } finally {
      busy = null;
    }
  }
</script>

<dialog bind:this={dialog} aria-label="Find on Steam" onclose={() => opener?.focus()}>
  <h2>Find this game on Steam</h2>
  <p class="muted">Link {title} to a Steam game, then its details are downloaded.</p>
  <form onsubmit={(event) => { event.preventDefault(); void search(); }}>
    <input type="text" aria-label="Search Steam" bind:value={query} bind:this={input} />
    <Button type="submit" disabled={busy !== null || !query.trim()}>Search</Button>
  </form>
  {#if live}
    <p class="error" role="alert">Close the game first.</p>
  {/if}
  {#if busy}
    <p class="muted" role="status">{busy === 'searching' ? 'Searching…' : 'Linking…'}</p>
  {/if}
  {#if error}
    <p class="error" role="alert">
      {friendly(error)}
      {#if !hasFriendly(error.code)}<span class="mono">{error.code}</span>{/if}
      {#if PROVIDER_MISSING.has(error.code)}
        <br />Enable a Steam metadata extension in Extensions.
      {/if}
    </p>
  {/if}
  {#if results}
    <MatchResults
      {results} {searched} blockOf={(candidate) => pickBlock(candidate, gameId)}
      disabled={busy !== null || live} onpick={(candidate) => void pick(candidate)}
    />
  {/if}
  <div class="actions">
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
  </div>
</dialog>

<style>
  dialog {
    width: min(34rem, 100vw - 2rem);
    margin: auto;
    padding: 1.25rem;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  dialog > :global(*) {
    margin-top: 0.75rem;
  }

  h2 {
    margin-top: 0;
  }

  form {
    display: flex;
    gap: 0.5rem;
  }

  form input {
    flex: 1;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
  }
</style>
