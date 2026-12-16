<script lang="ts">
  import { untrack } from 'svelte';
  import { effectiveOf } from '../../effective';
  import { dateToLastPlayed, formatPlaytimeInput, lastPlayedToDate, parsePlaytime } from '../../edit-fields';
  import { resetField, type EditDraft } from '../../edit-logic';
  import { formatDate } from '../../format';
  import { library } from '../../stores/library.svelte';
  import type { GameEntity } from '../../types';
  import { MAX_PLAY_COUNT } from '../../user-types';
  import Button from '../ui/Button.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import FieldRow from './FieldRow.svelte';
  import RelinkDialog from './RelinkDialog.svelte';

  type Props = { draft: EditDraft; game: GameEntity };

  let { draft = $bindable(), game }: Props = $props();

  let relink = $state<RelinkDialog>();

  const LIBRARIES: Record<string, string> = { steam: 'Steam', local: 'Local' };

  let details = $derived(draft.details);
  // The dialog holds the game as it was opened; a relink changes the library's copy.
  let current = $derived(library.find(game.id));
  let storeId = $derived(current?.canonicalId ?? game.canonicalId);
  let live = $derived(current?.state === 'Running' || current?.state === 'Suspended');
  // What the ledger holds, with no override on top.
  let ledger = $derived(effectiveOf({ ...game, user: undefined }));
  let namespace = $derived(storeId.split(':')[0] ?? '');
  let gameId = $derived(storeId.slice(storeId.indexOf(':') + 1));

  // The text shows the effective time; only a valid edit becomes an override.
  let playText = $state('');
  let parsed = $derived(parsePlaytime(playText));
  $effect(() => {
    const seconds = draft.details.playtimeSecondsOverride ?? ledger.playtimeSeconds;
    // Typing must not rewrite the text underneath the cursor.
    if (untrack(() => parsePlaytime(playText)) !== seconds) playText = formatPlaytimeInput(seconds);
  });

  function editPlaytime(value: string): void {
    playText = value;
    const seconds = parsePlaytime(value);
    if (seconds !== null) draft.details.playtimeSecondsOverride = seconds;
  }

  function editCount(value: string): void {
    const count = Number(value);
    draft.details.playCountOverride =
      value === '' ? null : Number.isInteger(count) && count >= 0 ? count : draft.details.playCountOverride;
  }
</script>

<div class="cols">
  <div class="col">
    <FieldRow
      label="Last played"
      id="edit-last-played"
      overridden={details.lastPlayedOverride !== null}
      onreset={() => (draft = resetField(draft, 'lastPlayedOverride'))}
    >
      <input
        id="edit-last-played"
        type="date"
        value={details.lastPlayedOverride ? lastPlayedToDate(details.lastPlayedOverride) : ''}
        oninput={(event) =>
          (draft.details.lastPlayedOverride = event.currentTarget.value
            ? dateToLastPlayed(event.currentTarget.value)
            : null)}
      />
      {#if details.lastPlayedOverride === null}
        <span class="hint aside">{ledger.lastPlayed ? formatDate(ledger.lastPlayed) : 'Never'}</span>
      {/if}
    </FieldRow>
    <FieldRow
      label="Time played"
      id="edit-playtime"
      overridden={details.playtimeSecondsOverride !== null}
      onreset={() => (draft = resetField(draft, 'playtimeSecondsOverride'))}
    >
      <input
        id="edit-playtime"
        type="text"
        class="mono"
        value={playText}
        aria-invalid={parsed === null}
        oninput={(event) => editPlaytime(event.currentTarget.value)}
      />
      <span class="hint aside" role="status">
        {parsed === null ? 'Use 2h 24m, 2h, 45m or minutes.' : formatPlaytimeInput(parsed)}
      </span>
    </FieldRow>
    <FieldRow
      label="Play count"
      id="edit-play-count"
      overridden={details.playCountOverride !== null}
      onreset={() => (draft = resetField(draft, 'playCountOverride'))}
    >
      <input
        id="edit-play-count"
        type="number"
        min="0"
        max={MAX_PLAY_COUNT}
        class="mono"
        value={details.playCountOverride ?? ledger.playCount}
        oninput={(event) => editCount(event.currentTarget.value)}
      />
    </FieldRow>
    <FieldRow label="Hidden">
      <Toggle label="Hidden" checked={details.hidden} onchange={(on) => (draft.details.hidden = on)} />
    </FieldRow>
    <FieldRow label="Favorite">
      <Toggle label="Favorite" checked={details.favorite} onchange={(on) => (draft.details.favorite = on)} />
    </FieldRow>
  </div>
  <div class="col">
    <FieldRow label="Game id" id="edit-game-id">
      <input id="edit-game-id" class="mono" type="text" readonly value={gameId} />
    </FieldRow>
    <FieldRow label="Database id" id="edit-db-id">
      <input id="edit-db-id" class="mono" type="text" readonly value={game.id} />
    </FieldRow>
    <FieldRow label="Library" id="edit-library">
      <input id="edit-library" type="text" readonly value={LIBRARIES[namespace] ?? namespace} />
    </FieldRow>
    <FieldRow label="Linked store id" id="edit-store-id">
      <input id="edit-store-id" class="mono" type="text" readonly value={storeId} />
      <Button disabled={live} title={live ? 'Close the game first' : undefined} onclick={() => relink?.show()}>
        Change…
      </Button>
    </FieldRow>
  </div>
</div>
<RelinkDialog bind:this={relink} gameId={game.id} fallbackId={game.canonicalId} />

<style>
  .cols {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3) var(--space-6);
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

  @media (max-width: 52rem) {
    .cols {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
