<script lang="ts">
  import type { GameView } from '../../game';
  import { snapshotCoverage } from '../../snapshot-coverage';
  import Pill from '../ui/Pill.svelte';

  type Props = { game: GameView; hasEmulatorSaves: boolean };

  let { game, hasEmulatorSaves }: Props = $props();
  let items = $derived(snapshotCoverage(game, hasEmulatorSaves));
</script>

<div class="coverage">
  <span class="muted">Snapshots include</span>
  {#each items as item (item.kind)}
    <Pill tone="neutral">{item.label}</Pill>
  {/each}
</div>

<style>
  .coverage {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.375rem;
    margin-bottom: 0.5rem;
  }
</style>
