<script lang="ts">
  import { api, toEngineError } from '../../api';
  import { parseStoreId } from '../../setup-logic';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import { library } from '../../stores/library.svelte';
  import type { EngineError } from '../../types';
  import Dialog from '../patterns/Dialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  let { gameId, fallbackId }: { gameId: string; fallbackId: string } = $props();

  let dialog = $state<ReturnType<typeof Dialog>>();
  let text = $state('');
  let busy = $state(false);
  let error = $state<EngineError | null>(null);

  let parsed = $derived(parseStoreId(text));
  let current = $derived(library.find(gameId));
  let live = $derived(current?.state === 'Running' || current?.state === 'Suspended');

  export function show(): void {
    text = '';
    error = null;
    dialog?.show();
  }

  async function relink(): Promise<void> {
    if (!parsed.ok) return;
    busy = true;
    error = null;
    try {
      await api.relinkGame(gameId, parsed.id);
      await library.refresh(gameId);
      // The new id's details replace the old ones; the player's own edits are not touched.
      void libraryEdit.startRefresh(gameId, true);
      dialog?.close();
    } catch (caught) {
      error = toEngineError(caught);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog
  bind:this={dialog}
  size="sm"
  title="Change linked store id"
  lede="Currently {current?.canonicalId ?? fallbackId}. The game keeps its saves, playtime and your edits; its store details are fetched again for the new id."
>
  <label>
    New store id
    <input type="text" class="mono" placeholder="1245620 or steam:1245620" bind:value={text} />
  </label>
  {#if text.trim()}
    {#if parsed.ok}
      <p class="hint" role="status">Will link to {parsed.id}</p>
    {:else}
      <Notice tone="error" role="status">{parsed.message}</Notice>
    {/if}
  {/if}
  {#if live}
    <Notice tone="error">Close the game before changing its id.</Notice>
  {/if}
  {#if error}
    <Notice tone="error" {error} />
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" disabled={!parsed.ok || busy || live} onclick={() => void relink()}>
      {busy ? 'Relinking…' : 'Relink'}
    </Button>
  {/snippet}
</Dialog>

<style>
  label {
    display: grid;
    gap: var(--space-1);
    font-size: var(--text-sm);
  }
</style>
