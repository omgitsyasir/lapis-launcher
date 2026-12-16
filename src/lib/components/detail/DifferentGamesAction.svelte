<script lang="ts">
  import type { GameView } from '../../game';
  import { aliasLabels, capitalize } from '../../alias-label';
  import { splitAlias } from '../../stores/split-alias.svelte';
  import { sync } from '../../stores/sync.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  let { game }: { game: GameView } = $props();

  let dialog = $state<Dialog>();
  /** The merged record to split off; the first unless the player picks another. */
  let picked = $state<string | null>(null);
  let alias = $derived(picked && game.aliases.includes(picked) ? picked : (game.aliases[0] ?? null));

  let labels = $derived(aliasLabels(game.aliases, sync.devices.map((device) => device.name)));

  export function show(): void {
    picked = null;
    splitAlias.error = null;
    if (sync.devices.length === 0) void sync.readDevices();
    dialog?.show();
  }

  async function split(): Promise<void> {
    if (alias && (await splitAlias.split(game.id, alias))) dialog?.close();
    // Without the call in this core there is nothing to confirm: the menu entry is gone.
    else if (splitAlias.unavailable) dialog?.close();
  }
</script>

<Dialog
  bind:this={dialog}
  size="sm"
  title="These are different games"
  lede="Lapis merged these because they share a store id. Splitting keeps them apart for good."
>
  {#if game.aliases.length > 1}
    <fieldset>
      <legend class="hint">Which record should be split off?</legend>
      {#each game.aliases as id (id)}
        <label>
          <input type="radio" name="alias-{game.id}" value={id} checked={alias === id} onchange={() => (picked = id)} />
          {capitalize(labels[id] ?? 'the other record')}
        </label>
      {/each}
    </fieldset>
  {:else if alias}
    <p>{capitalize(labels[alias] ?? 'the other record')} is shown apart again.</p>
  {/if}
  {#if splitAlias.error}
    <Notice tone="error" error={splitAlias.error} />
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" disabled={splitAlias.busy || !alias} onclick={() => void split()}>
      Keep them apart
    </Button>
  {/snippet}
</Dialog>

<style>
  fieldset {
    display: grid;
    gap: var(--space-2);
    border: 0;
    padding: 0;
  }

  label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
