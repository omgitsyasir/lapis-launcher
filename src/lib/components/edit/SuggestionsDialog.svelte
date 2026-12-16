<script lang="ts">
  import { api, toEngineError } from '../../api';
  import {
    addPick, inDraft, picksOf, warningText, type PickRow, type RuleDraft,
  } from '../../suggestion-logic';
  import type { RuleSuggestions } from '../../suggestion-types';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import RuleSuggestionList from './RuleSuggestionList.svelte';

  // Add only changes the draft; the Edit Game dialog's own Save writes it.
  type Props = { gameId: string; rules: RuleDraft };

  let { gameId, rules }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let opener: HTMLElement | null = null;
  let busy = $state(false);
  let error = $state<EngineError | null>(null);
  let found = $state<RuleSuggestions | null>(null);

  let rows = $derived(found ? picksOf(found) : []);
  let warning = $derived(found ? warningText(found.warnings) : null);

  const GROUPS: { kind: PickRow['kind']; title: string }[] = [
    { kind: 'save', title: 'Save locations' },
    { kind: 'config', title: 'Config files' },
    { kind: 'achievement', title: 'Achievement sources' },
  ];

  const groupRows = (kind: PickRow['kind']) => rows.filter((row) => row.kind === kind);
  const items = (kind: PickRow['kind']) =>
    groupRows(kind).map(({ label, reason, pick }) => ({ label, reason, added: inDraft(rules, pick) }));

  export async function show(): Promise<void> {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    busy = true;
    error = null;
    found = null;
    dialog?.showModal();
    try {
      found = await api.suggestRules(gameId);
    } catch (caught) {
      error = toEngineError(caught);
    }
    busy = false;
  }
</script>

<dialog bind:this={dialog} aria-label="Suggestions" onclose={() => opener?.focus()}>
  <h2>Suggestions</h2>
  {#if busy}
    <p class="muted" role="status">Looking for suggestions…</p>
  {:else if error}
    <p class="error" role="alert">{error.message} ({error.code})</p>
  {:else if found && rows.length === 0}
    <p class="muted">No suggestions for this game.</p>
  {/if}
  {#each GROUPS as group (group.kind)}
    <RuleSuggestionList
      title={group.title}
      items={items(group.kind)}
      onadd={(index) => addPick(rules, groupRows(group.kind)[index].pick)}
    />
  {/each}
  {#if warning}
    <p class="muted">{warning}</p>
  {/if}
  {#if rows.length}
    <p class="muted">Added rules are saved with the dialog's Save.</p>
  {/if}
  <div class="actions">
    <Button onclick={() => dialog?.close()}>Close</Button>
  </div>
</dialog>

<style>
  dialog {
    width: min(34rem, 100vw - 2rem);
    max-height: calc(100vh - 2rem);
    margin: auto;
    padding: 1.25rem;
    overflow-y: auto;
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

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
  }
</style>
