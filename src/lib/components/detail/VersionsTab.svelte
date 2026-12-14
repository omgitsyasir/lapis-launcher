<script lang="ts">
  import type { GameView } from '../../game';
  import { versions } from '../../stores/versions.svelte';
  import InstalledVersionCard from './InstalledVersionCard.svelte';
  import LatestVersionCard from './LatestVersionCard.svelte';

  let { game }: { game: GameView } = $props();

  $effect(() => {
    void versions.loadUpdater(game.id);
  });
</script>

<InstalledVersionCard {game} />
<LatestVersionCard {game} />
