<script lang="ts">
  import { onMount } from 'svelte';
  import { formatDate, shortId } from '../../format';
  import { snapshotDevice } from '../../save-history-logic';
  import { lineageNote, snapshotCoverage } from '../../snapshot-coverage';
  import { emulator } from '../../stores/emulator.svelte';
  import { library } from '../../stores/library.svelte';
  import { entryKey, saves } from '../../stores/saves.svelte';
  import { sync } from '../../stores/sync.svelte';
  import { ui } from '../../stores/ui.svelte';
  import SnapshotCategories from '../detail/SnapshotCategories.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import ReadError from '../shell/ReadError.svelte';

  onMount(() => void sync.start());

  const device = (id: string | null) => snapshotDevice(sync.devices, id);

  const fallback = (gameId: string) =>
    snapshotCoverage(library.find(gameId) ?? {}, emulator.status.get(gameId)?.binding != null);
</script>

<h1>Saves & Profiles</h1>
<ReadError what="saves" error={saves.error} />
<ul>
  {#each saves.entries as save, index (entryKey(save, index))}
    <Card as="li">
      <div class="row">
        <div class="text">
          <h2>{library.title(save.gameId)}</h2>
          {#if save.note}
            <p>{lineageNote(save.note)}</p>
          {/if}
          <p class="mono muted">{shortId(save.saveId)} · {formatDate(save.savedAt)} · {save.provider}{#if device(save.deviceId)} · {device(save.deviceId)}{/if}</p>
          <SnapshotCategories entry={save} fallback={fallback(save.gameId)} />
        </div>
        {#if saves.hasConflict(save)}
          <Pill tone="warn">Save conflict</Pill>
        {/if}
        <Button size="sm" onclick={() => ui.go({ kind: 'game', id: save.gameId })}>Open game</Button>
      </div>
    </Card>
  {:else}
    {#if !saves.error}
      <li class="muted">No snapshots yet.</li>
    {/if}
  {/each}
</ul>

<style>
  h1 {
    margin-bottom: 1rem;
  }

  ul {
    display: grid;
    gap: 0.625rem;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem;
  }

  .text {
    flex: 1 1 12rem;
  }
</style>
