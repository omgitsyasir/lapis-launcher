<script lang="ts">
  import { friendly, hasFriendly } from '../../play-errors';
  import type { GameView } from '../../game';
  import type { UninstallChoice } from '../../play-types';
  import { hasWork } from '../../uninstall-plan';
  import { uninstall } from '../../stores/uninstall.svelte';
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

  let dialog = $state<HTMLDialogElement>();
  let choice = $state<UninstallChoice>(fresh());
  let adopted = $derived(game.installOrigin === 'Adopted');
  let confirming = $state(false);
  let opener: HTMLElement | null = null;

  function fresh(): UninstallChoice {
    return {
      files: game.installOrigin !== 'Adopted', saves: false, snapshots: false, media: false, removeRecord: false,
      allowAdopted: false,
    };
  }

  export function show(): void {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    choice = fresh();
    confirming = false;
    uninstall.reset();
    dialog?.showModal();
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

<dialog bind:this={dialog} aria-label="Uninstall {game.title}" onclose={() => opener?.focus()}>
  <form onsubmit={(event) => event.preventDefault()}>
    <h2>Uninstall {game.title}</h2>
    <fieldset disabled={uninstall.running}>
      <legend class="muted">What to remove</legend>
      {#each FIELDS as field (field.key)}
        <label>
          <input type="checkbox" bind:checked={choice[field.key]} onchange={changed} />
          <span>
            {field.label}
            {#if field.hint}<small class="muted">{field.hint}</small>{/if}
            {#if field.key === 'files' && adopted}
              <small class="muted">
                You added this folder yourself, so files are kept unless you tick this and the allow box below.
              </small>
            {/if}
          </span>
        </label>
      {/each}
      {#if game.installOrigin === 'Adopted'}
        <label>
          <input type="checkbox" bind:checked={choice.allowAdopted} onchange={changed} />
          <span>
            Allow deleting in a folder I added
            <small class="muted">You added this folder by hand; Lapis will not delete in it otherwise.</small>
          </span>
        </label>
      {/if}
    </fieldset>
    {#if uninstall.error}
      <p class="error" role="alert">
        {friendly(uninstall.error)}
        {#if !hasFriendly(uninstall.error.code)}<span class="mono">{uninstall.error.code}</span>{/if}
      </p>
    {/if}
    {#if uninstall.plan}
      <UninstallPlanList plan={uninstall.plan} />
    {:else if uninstall.planning}
      <p class="muted" role="status">Working out what would be removed…</p>
    {/if}
    <div class="actions">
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
    </div>
  </form>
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

  form,
  fieldset {
    display: grid;
    gap: 0.75rem;
  }

  fieldset {
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    border: 0;
  }

  label {
    display: flex;
    align-items: flex-start;
    gap: 0.5rem;
  }

  label span {
    display: grid;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
  }

  .danger :global(.button.primary) {
    background: var(--status-error);
    color: var(--bg-canvas);
  }
</style>
