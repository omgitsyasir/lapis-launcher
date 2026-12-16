<script lang="ts">
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import Button from '../ui/Button.svelte';

  let { gameId, ondone }: { gameId: string; ondone: () => void } = $props();

  let dialog = $state<ReturnType<typeof Dialog>>();
  let replace = $state(false);

  export function show(): void {
    replace = false;
    dialog?.show();
  }

  async function download(): Promise<void> {
    dialog?.close();
    await libraryEdit.startRefresh(gameId, replace);
    if (libraryEdit.refreshOf(gameId).status === 'done') ondone();
  }
</script>

<Dialog bind:this={dialog} size="sm" title="Download metadata">
  <fieldset>
    <legend>What to do with the store details</legend>
    <label>
      <input type="radio" name="metadata-mode" checked={!replace} onchange={() => (replace = false)} />
      Fill empty fields only
    </label>
    <label>
      <input type="radio" name="metadata-mode" checked={replace} onchange={() => (replace = true)} />
      Replace store details
    </label>
  </fieldset>
  <p class="hint">Your own edits are always kept.</p>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" onclick={() => void download()}>Download</Button>
  {/snippet}
</Dialog>

<style>
  fieldset {
    display: grid;
    gap: var(--space-2);
    padding: 0;
    border: 0;
  }

  label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  legend {
    padding: 0;
    font-family: var(--font-heading);
    font-size: 0.9375rem;
    font-weight: 600;
    line-height: 1.2;
  }
</style>
