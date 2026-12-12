<script lang="ts">
  import { formatPlaytime } from '../../format';
  import { library } from '../../stores/library.svelte';
  import Card from '../ui/Card.svelte';
  import PlaytimeHeatmap from './PlaytimeHeatmap.svelte';

  let days = $derived(library.days ?? []);
  let pastYear = $derived(days.reduce((sum, day) => sum + day.minutes, 0));
  let active = $derived(days.filter((day) => day.minutes > 0).length);
  let played = $derived(
    library.games
      .filter((game) => game.playtimeMinutes > 0)
      .sort((a, b) => b.playtimeMinutes - a.playtimeMinutes),
  );
</script>

<h1>Stats</h1>
<div class="stack">
  <div class="totals">
    <Card>
      <p class="muted">All time</p>
      <p class="mono figure">{formatPlaytime(library.totalMinutes)}</p>
    </Card>
    {#if days.length}
      <Card>
        <p class="muted">Past year</p>
        <p class="mono figure">{formatPlaytime(pastYear)}</p>
      </Card>
      <Card>
        <p class="muted">Days played</p>
        <p class="mono figure">{active}</p>
      </Card>
    {/if}
  </div>
  {#if days.length}
    <Card>
      <h2>Playtime</h2>
      <PlaytimeHeatmap {days} />
    </Card>
  {/if}
  <Card>
    <h2>By game</h2>
    <ul>
      {#each played as game (game.id)}
        <li>
          <span>{game.title}</span>
          <span class="mono muted">{formatPlaytime(game.playtimeMinutes)}</span>
        </li>
      {:else}
        <li class="muted">No playtime recorded yet.</li>
      {/each}
    </ul>
  </Card>
  {#if library.days === null}
    <p class="muted">Daily history is not available in this engine version.</p>
  {/if}
</div>

<style>
  h1 {
    margin-bottom: 1rem;
  }

  h2 {
    margin-bottom: 0.75rem;
  }

  .stack {
    display: grid;
    gap: 0.75rem;
  }

  .totals {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(10rem, 100%), 1fr));
    gap: 0.75rem;
  }

  .figure {
    font-size: 1.375rem;
  }

  li {
    display: flex;
    justify-content: space-between;
    gap: 0.75rem;
    padding: 0.25rem 0;
  }
</style>
