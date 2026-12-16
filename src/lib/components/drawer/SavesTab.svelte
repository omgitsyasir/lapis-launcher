<script lang="ts">
  import { formatDate, shortId } from '../../format';
  import { lineageNote, snapshotCoverage } from '../../snapshot-coverage';
  import { emulator } from '../../stores/emulator.svelte';
  import { library } from '../../stores/library.svelte';
  import { entryKey, saves } from '../../stores/saves.svelte';
  import SnapshotCategories from '../detail/SnapshotCategories.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import ReadError from '../shell/ReadError.svelte';

  const fallback = (gameId: string) =>
    snapshotCoverage(library.find(gameId) ?? {}, emulator.status.get(gameId)?.binding != null);
</script>

<ReadError what="saves" error={saves.error} />
<ul>
  {#each saves.entries as save, index (entryKey(save, index))}
    <Card as="li">
      <h3>{library.title(save.gameId)}</h3>
      {#if save.note}
        <p>{lineageNote(save.note)}</p>
      {/if}
      <p class="mono muted">{shortId(save.saveId)} · {formatDate(save.savedAt)} · {save.provider}</p>
      <SnapshotCategories entry={save} fallback={fallback(save.gameId)} />
      {#if saves.hasConflict(save)}
        <Pill tone="warn">Conflict</Pill>
      {/if}
    </Card>
  {:else}
    {#if !saves.error}
      <li class="muted">No snapshots yet.</li>
    {/if}
  {/each}
</ul>

<style>
  ul {
    display: grid;
    gap: 0.5rem;
  }

  .mono {
    font-size: 0.75rem;
  }
</style>
