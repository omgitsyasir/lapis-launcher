<script lang="ts">
  import { tick } from 'svelte';
  import { api, toEngineError } from '../../api';
  import { pickBlock } from '../../metadata-match';
  import { PROVIDER_MISSING, type Candidate } from '../../search-types';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import { library } from '../../stores/library.svelte';
  import { friendly, hasFriendly } from '../../play-errors';
  import type { EngineError } from '../../types';
  import Dialog from '../patterns/Dialog.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import MatchResults from './MatchResults.svelte';

  type Props = { gameId: string; title: string; ondone: () => void };

  let { gameId, title, ondone }: Props = $props();

  let dialog = $state<ReturnType<typeof Dialog>>();
  let query = $state('');
  let input = $state<HTMLInputElement>();
  let searched = $state('');
  let results = $state<Candidate[] | null>(null);
  let busy = $state<'searching' | 'linking' | null>(null);
  let error = $state<EngineError | null>(null);

  let current = $derived(library.find(gameId));
  let live = $derived(current?.state === 'Running' || current?.state === 'Suspended');

  export function show(): void {
    query = title;
    results = null;
    error = null;
    busy = null;
    dialog?.show();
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

<Dialog
  bind:this={dialog}
  size="md"
  title="Find this game on Steam"
  label="Find on Steam"
  lede="Link {title} to a Steam game, then its details are downloaded."
>
  <form onsubmit={(event) => { event.preventDefault(); void search(); }}>
    <input type="text" aria-label="Search Steam" bind:value={query} bind:this={input} />
    <Button type="submit" disabled={busy !== null || !query.trim()}>Search</Button>
  </form>
  {#if live}
    <Notice tone="error">Close the game first.</Notice>
  {/if}
  {#if busy}
    <EmptyState status text={busy === 'searching' ? 'Searching…' : 'Linking…'} />
  {/if}
  {#if error}
    <Notice tone="error">
      {friendly(error)}
      {#if !hasFriendly(error.code)}<span class="mono">{error.code}</span>{/if}
      {#if PROVIDER_MISSING.has(error.code)}
        <br />Enable a Steam metadata extension in Extensions.
      {/if}
    </Notice>
  {/if}
  {#if results}
    <MatchResults
      {results} {searched} blockOf={(candidate) => pickBlock(candidate, gameId)}
      disabled={busy !== null || live} onpick={(candidate) => void pick(candidate)}
    />
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
  {/snippet}
</Dialog>

<style>
  form {
    display: flex;
    gap: var(--space-2);
  }

  form input {
    flex: 1;
  }
</style>
