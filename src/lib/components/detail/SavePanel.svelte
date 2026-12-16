<script lang="ts">
  import Save from 'lucide-svelte/icons/save';
  import { formatBytes, formatDate, shortId } from '../../format';
  import type { GameView } from '../../game';
  import { lineageNote, snapshotCoverage } from '../../snapshot-coverage';
  import { emulator } from '../../stores/emulator.svelte';
  import { library } from '../../stores/library.svelte';
  import { entryKey, saves } from '../../stores/saves.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import ReadError from '../shell/ReadError.svelte';
  import SnapshotCategories from './SnapshotCategories.svelte';
  import SnapshotCoverage from './SnapshotCoverage.svelte';

  let { game }: { game: GameView } = $props();

  let entries = $derived(saves.of(game.id));
  let latest = $derived(entries[0]);
  let hasEmulatorSaves = $derived(emulator.status.get(game.id)?.binding != null);
  let coverage = $derived(snapshotCoverage(game, hasEmulatorSaves));
  let blocked = $derived(
    game.state === 'Running' || game.state === 'Suspended' || library.pending.has(game.id),
  );
  /** The history entry whose restore is waiting for a second click. */
  let confirming = $state<string | null>(null);

  function restore(saveId: string): void {
    confirming = null;
    void saves.restore(game.id, saveId);
  }
</script>

<Card>
  <SectionHeader title="Saves">
    {#snippet actions()}
      <Button size="sm" icon={Save} disabled={blocked} onclick={() => void saves.snapshot(game.id)}>
        Snapshot now
      </Button>
    {/snippet}
  </SectionHeader>
  <SnapshotCoverage {game} {hasEmulatorSaves} />
  {#if latest}
    <p class="hint">
      Last snapshot {formatDate(latest.savedAt)}{latest.sizeBytes === null ? '' : `, ${formatBytes(latest.sizeBytes)}`}{latest.label ? `, “${latest.label}”` : ''}
    </p>
  {/if}
  <ReadError what="saves" error={entries.length ? null : saves.error} />
  <ul>
    {#each entries as entry, index (entryKey(entry, index))}
      {@const key = entryKey(entry, index)}
      <li class="list-row">
        <div class="row">
          <div class="text">
            <p class="mono">{shortId(entry.saveId)} · {formatDate(entry.savedAt)}</p>
            <p class="hint">{lineageNote(entry.note) ?? entry.provider}</p>
            <SnapshotCategories {entry} fallback={coverage} />
          </div>
          {#if saves.hasConflict(entry)}
            <Pill tone="warn">Conflict</Pill>
          {/if}
          {#if confirming !== key}
            <Button size="sm" disabled={blocked} onclick={() => (confirming = key)}>
              Restore
            </Button>
          {/if}
        </div>
        {#if confirming === key}
          <div class="row" role="group" aria-label="Confirm restore">
            <p class="text">Restore this snapshot? Your current saves are not lost: they are kept as a new snapshot first.</p>
            <Button size="sm" variant="primary" disabled={blocked} onclick={() => restore(entry.saveId)}>
              Confirm restore
            </Button>
            <Button size="sm" onclick={() => (confirming = null)}>Cancel</Button>
          </div>
        {/if}
      </li>
    {:else}
      {#if !saves.error}
        <EmptyState as="li" text="No snapshots yet." />
      {/if}
    {/each}
  </ul>
</Card>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  ul {
    margin-top: var(--space-2);
  }

  .row + .row {
    margin-top: var(--space-2);
  }

  .text {
    flex: 1 1 10rem;
  }
</style>
