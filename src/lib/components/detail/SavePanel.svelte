<script lang="ts">
  import History from 'lucide-svelte/icons/history';
  import Save from 'lucide-svelte/icons/save';
  import { formatBytes, formatDate, shortId } from '../../format';
  import type { GameView } from '../../game';
  import { lineageNote, snapshotCoverage } from '../../snapshot-coverage';
  import { emulator } from '../../stores/emulator.svelte';
  import { conflicts } from '../../stores/conflicts.svelte';
  import { library } from '../../stores/library.svelte';
  import { entryKey, saves } from '../../stores/saves.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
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

  const retry = (): void => void saves.readAll().catch(() => undefined);

  let lastSnapshot = $derived(
    latest
      ? `Last snapshot ${formatDate(latest.savedAt)}${latest.sizeBytes === null ? '' : `, ${formatBytes(latest.sizeBytes)}`}${latest.label ? `, “${latest.label}”` : ''}.`
      : 'No snapshots yet.',
  );

  function restore(saveId: string): void {
    confirming = null;
    void saves.restore(game.id, saveId);
  }
</script>

<div class="block">
  <SettingsRow
    icon={History}
    title="Snapshots"
    description="A copy of your saves you can go back to. {lastSnapshot}"
  >
    {#snippet control()}
      <Button size="sm" icon={Save} disabled={blocked} onclick={() => void saves.snapshot(game.id)}>
        Snapshot now
      </Button>
    {/snippet}
  </SettingsRow>
  {#if conflicts.has(game.id)}
    <div class="pad">
      <ProblemRow
        message="Your saves differ between devices."
        fixLabel="Resolve"
        onfix={() => conflicts.open(game.id)}
      />
    </div>
  {/if}
  <div class="pad"><SnapshotCoverage {game} {hasEmulatorSaves} /></div>
  {#if saves.error && !entries.length}
    <div class="pad">
      <ProblemRow
        message="Your snapshots could not be read."
        code={saves.error.code}
        detail={saves.error.message}
        fixLabel="Try again"
        onfix={retry}
      />
    </div>
  {/if}
  <ul>
    {#each entries as entry, index (entryKey(entry, index))}
      {@const key = entryKey(entry, index)}
      <li class="entry">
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
    {/each}
  </ul>
</div>

<style>
  .pad {
    padding: 0 var(--space-4) var(--space-2);
  }

  .entry {
    padding: var(--space-3) var(--space-4);
    border-top: 1px solid var(--border-subtle);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .row + .row {
    margin-top: var(--space-2);
  }

  .text {
    flex: 1 1 10rem;
  }

  .block:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }
</style>
