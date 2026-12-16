<script lang="ts">
  import { api, toEngineError } from '../../api';
  import {
    addPick, inDraft, picksOf, warningText, type PickRow, type RuleDraft,
  } from '../../suggestion-logic';
  import type { RuleSuggestions } from '../../suggestion-types';
  import type { EngineError } from '../../types';
  import Dialog from '../patterns/Dialog.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import RuleSuggestionList from './RuleSuggestionList.svelte';

  // Add only changes the draft; the Edit Game dialog's own Save writes it.
  type Props = { gameId: string; rules: RuleDraft };

  let { gameId, rules }: Props = $props();

  let dialog = $state<ReturnType<typeof Dialog>>();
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
    busy = true;
    error = null;
    found = null;
    dialog?.show();
    try {
      found = await api.suggestRules(gameId);
    } catch (caught) {
      error = toEngineError(caught);
    }
    busy = false;
  }
</script>

<Dialog bind:this={dialog} size="md" title="Suggestions">
  {#if busy}
    <EmptyState status text="Looking for suggestions…" />
  {:else if error}
    <Notice tone="error" {error} />
  {:else if found && rows.length === 0}
    <EmptyState text="No suggestions for this game." />
  {/if}
  {#each GROUPS as group (group.kind)}
    <RuleSuggestionList
      title={group.title}
      items={items(group.kind)}
      onadd={(index) => addPick(rules, groupRows(group.kind)[index].pick)}
    />
  {/each}
  {#if warning}
    <p class="hint">{warning}</p>
  {/if}
  {#if rows.length}
    <p class="hint">Added rules are saved with the dialog's Save.</p>
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Close</Button>
  {/snippet}
</Dialog>
