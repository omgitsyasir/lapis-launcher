<script lang="ts">
  import type { GameView } from '../../game';
  import { snapshotCoverage } from '../../snapshot-coverage';
  import Pill from '../ui/Pill.svelte';

  type Props = { game: GameView; hasEmulatorSaves: boolean };

  let { game, hasEmulatorSaves }: Props = $props();
  let items = $derived(snapshotCoverage(game, hasEmulatorSaves));
</script>

<div class="coverage">
  <span class="hint">Snapshots include</span>
  {#each items as item (item.kind)}
    <Pill tone="neutral">{item.label}</Pill>
  {/each}
</div>

<style>
  .coverage {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-bottom: var(--space-2);
  }
</style>
