<script lang="ts">
  import { mergeDlc } from '../../dlc-logic';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import DlcCard from './DlcCard.svelte';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();

  let items = $derived(mergeDlc(details?.dlc ?? [], game.dlc));
</script>

<ul>
  {#each items as item (item.key)}
    <DlcCard {item} gameId={game.id} />
  {/each}
</ul>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: 0.75rem;
  }
</style>
