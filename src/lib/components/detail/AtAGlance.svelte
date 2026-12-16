<script lang="ts">
  import { gameLinks, glanceRows, glanceTags, glanceTiles } from '../../glance-logic';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import { clock } from '../../stores/clock.svelte';
  import { compat } from '../../stores/compat.svelte';
  import { saves } from '../../stores/saves.svelte';
  import Card from '../ui/Card.svelte';
  import CardLabel from './CardLabel.svelte';
  import CompatCard from './CompatCard.svelte';
  import GlanceDetails from './GlanceDetails.svelte';
  import GlanceTiles from './GlanceTiles.svelte';

  type Props = { game: GameView; details: GameDetails | null; loading: boolean };

  let { game, details, loading }: Props = $props();

  let tiles = $derived(
    glanceTiles({
      details,
      cloud: saves.cloudOf(game.id),
      now: clock.now,
      probe: compat.cache.get(game.id)?.probe ?? null,
    }),
  );
  let rows = $derived(glanceRows({ developer: game.developer, details }));
  let tags = $derived(glanceTags(game.genre, details));
  let links = $derived(gameLinks(game.canonicalId, details?.website));
</script>

<Card class="glance" aria-label="At a glance">
  <CardLabel text="At a glance" />
  <div class="stack">
    <GlanceTiles {tiles} gameId={game.id} />
    <CompatCard {game} />
    <GlanceDetails {rows} {tags} {links} {loading} />
  </div>
</Card>

<style>
  .stack {
    display: grid;
    gap: var(--space-4);
  }
</style>
