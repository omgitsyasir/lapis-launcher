<script lang="ts">
  import { resetField, type EditDraft } from '../../edit-logic';
  import type { GameEntity } from '../../types';
  import { COMPLETION_LABELS, COMPLETION_STATUSES, type CompletionStatus } from '../../user-types';
  import ChipInput from './ChipInput.svelte';
  import FieldRow from './FieldRow.svelte';

  type Props = { draft: EditDraft; game: GameEntity };

  let { draft = $bindable(), game }: Props = $props();

  let meta = $derived(game.metadata);
  let details = $derived(draft.details);
  const text = (value: string): string | null => (value === '' ? null : value);
</script>

<div class="cols">
  <div class="col">
    <FieldRow label="Name" id="edit-title">
      <input id="edit-title" type="text" bind:value={draft.title} />
    </FieldRow>
    <FieldRow
      label="Sorting name"
      id="edit-sort"
      overridden={details.sortTitle !== null}
      onreset={() => (draft = resetField(draft, 'sortTitle'))}
    >
      <input
        id="edit-sort"
        type="text"
        value={details.sortTitle ?? ''}
        placeholder={meta.sortTitle || game.title}
        oninput={(event) => (draft.details.sortTitle = text(event.currentTarget.value))}
      />
    </FieldRow>
    <FieldRow
      label="Developers"
      id="edit-developers"
      overridden={details.developers !== null}
      onreset={() => (draft = resetField(draft, 'developers'))}
    >
      <ChipInput id="edit-developers" label="Developers" bind:value={draft.details.developers} provider={meta.developers} />
    </FieldRow>
    <FieldRow
      label="Publishers"
      id="edit-publishers"
      overridden={details.publishers !== null}
      onreset={() => (draft = resetField(draft, 'publishers'))}
    >
      <ChipInput id="edit-publishers" label="Publishers" bind:value={draft.details.publishers} provider={meta.publishers ?? []} />
    </FieldRow>
    <FieldRow
      label="Genres"
      id="edit-genres"
      overridden={details.genres !== null}
      onreset={() => (draft = resetField(draft, 'genres'))}
    >
      <ChipInput id="edit-genres" label="Genres" bind:value={draft.details.genres} provider={meta.genres} />
    </FieldRow>
    <FieldRow
      label="Tags"
      id="edit-tags"
      overridden={details.tags !== null}
      onreset={() => (draft = resetField(draft, 'tags'))}
    >
      <ChipInput id="edit-tags" label="Tags" bind:value={draft.details.tags} provider={meta.tags ?? []} />
    </FieldRow>
  </div>
  <div class="col">
    <FieldRow
      label="Release date"
      id="edit-released"
      overridden={details.releasedOn !== null}
      onreset={() => (draft = resetField(draft, 'releasedOn'))}
    >
      <input
        id="edit-released"
        type="date"
        value={details.releasedOn ?? ''}
        oninput={(event) => (draft.details.releasedOn = text(event.currentTarget.value))}
      />
      {#if details.releasedOn === null && meta.releasedOn}
        <span class="hint aside">Provider: {meta.releasedOn.slice(0, 10)}</span>
      {/if}
    </FieldRow>
    <FieldRow label="Completion status" id="edit-status">
      <select
        id="edit-status"
        value={details.completionStatus}
        onchange={(event) =>
          (draft.details.completionStatus = event.currentTarget.value as CompletionStatus)}
      >
        {#each COMPLETION_STATUSES as status (status)}
          <option value={status}>{COMPLETION_LABELS[status]}</option>
        {/each}
      </select>
    </FieldRow>
  </div>
</div>
<FieldRow
  label="Description"
  id="edit-description"
  overridden={details.description !== null}
  onreset={() => (draft = resetField(draft, 'description'))}
>
  <textarea
    id="edit-description"
    rows="8"
    value={details.description ?? ''}
    placeholder={meta.description ?? ''}
    oninput={(event) => (draft.details.description = text(event.currentTarget.value))}
  ></textarea>
</FieldRow>

<style>
  .cols {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3) var(--space-6);
    margin-bottom: var(--space-3);
  }

  .col {
    display: grid;
    align-content: start;
    gap: var(--space-3);
  }

  .aside {
    flex: 0 0 auto !important;
    padding-top: var(--space-2);
    white-space: nowrap;
  }

  textarea {
    width: 100%;
    padding: var(--space-2) var(--space-3);
    font: inherit;
    color: inherit;
    resize: vertical;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
  }

  @media (max-width: 52rem) {
    .cols {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
