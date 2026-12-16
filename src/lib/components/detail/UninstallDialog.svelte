<script lang="ts">
  import { friendly, hasFriendly } from '../../play-errors';
  import type { GameView } from '../../game';
  import type { UninstallChoice } from '../../play-types';
  import { hasWork } from '../../uninstall-plan';
  import { uninstall } from '../../stores/uninstall.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import UninstallPlanList from './UninstallPlanList.svelte';

  let { game }: { game: GameView } = $props();

  const FIELDS: { key: keyof UninstallChoice; label: string; hint?: string }[] = [
    { key: 'files', label: 'Delete game files' },
    { key: 'saves', label: 'Delete saves' },
    {
      key: 'snapshots',
      label: 'Delete save history',
      hint: 'Snapshots that are not stored anywhere else are lost for good.',
    },
    { key: 'media', label: 'Delete artwork' },
    { key: 'removeRecord', label: 'Remove from library', hint: 'Off keeps the game listed.' },
  ];

  let dialog = $state<ReturnType<typeof Dialog>>();
  let choice = $state<UninstallChoice>(fresh());
  let adopted = $derived(game.installOrigin === 'Adopted');
  let confirming = $state(false);

  function fresh(): UninstallChoice {
    return {
      files: game.installOrigin !== 'Adopted', saves: false, snapshots: false, media: false, removeRecord: false,
      allowAdopted: false,
    };
  }

  export function show(): void {
    choice = fresh();
    confirming = false;
    uninstall.reset();
    dialog?.show();
    void uninstall.preview(game.id, { ...choice });
  }

  function changed(): void {
    confirming = false;
    void uninstall.preview(game.id, { ...choice });
  }

  async function confirm(): Promise<void> {
    if (await uninstall.run(game.id, { ...choice })) dialog?.close();
    else confirming = false;
  }

  let empty = $derived(!hasWork(uninstall.plan));
  let recordOnly = $derived(!!uninstall.plan && uninstall.plan.items.length === 0 && uninstall.plan.removeRecord);
  let busy = $derived(uninstall.planning || uninstall.running);
</script>

<Dialog bind:this={dialog} size="md" title="Uninstall {game.title}">
  <fieldset disabled={uninstall.running}>
    <legend>What to remove</legend>
    {#each FIELDS as field (field.key)}
      <label>
        <input type="checkbox" bind:checked={choice[field.key]} onchange={changed} />
        <span>
          {field.label}
          {#if field.hint}<span class="hint">{field.hint}</span>{/if}
          {#if field.key === 'files' && adopted}
            <span class="hint">
              You added this folder yourself, so files are kept unless you tick this and the allow box below.
            </span>
          {/if}
        </span>
      </label>
    {/each}
    {#if game.installOrigin === 'Adopted'}
      <label>
        <input type="checkbox" bind:checked={choice.allowAdopted} onchange={changed} />
        <span>
          Allow deleting in a folder I added
          <span class="hint">You added this folder by hand; Lapis will not delete in it otherwise.</span>
        </span>
      </label>
    {/if}
  </fieldset>
  {#if uninstall.error}
    <Notice tone="error">
      {friendly(uninstall.error)}
      {#if !hasFriendly(uninstall.error.code)}<span class="mono">{uninstall.error.code}</span>{/if}
    </Notice>
  {/if}
  {#if uninstall.plan}
    <UninstallPlanList plan={uninstall.plan} />
  {:else if uninstall.planning}
    <EmptyState status text="Working out what would be removed…" />
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    {#if confirming}
      <span class="danger">
        <Button variant="primary" disabled={busy} onclick={() => void confirm()}>
          {uninstall.running ? 'Uninstalling…' : 'Confirm uninstall'}
        </Button>
      </span>
    {:else}
      <span class="danger">
        <Button variant="primary" disabled={busy || empty || !!uninstall.error} onclick={() => (confirming = true)}>
          {recordOnly ? 'Remove from library' : 'Uninstall'}
        </Button>
      </span>
    {/if}
  {/snippet}
</Dialog>

<style>
  fieldset {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    border: 0;
  }

  label {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  label span {
    display: grid;
  }

  .danger :global(.button.primary) {
    background: var(--status-error);
    color: var(--bg-canvas);
  }

  legend {
    padding: 0;
    font-family: var(--font-heading);
    font-size: 0.9375rem;
    font-weight: 600;
    line-height: 1.2;
  }
</style>
