<script lang="ts">
  import { formatPlaytime } from '../../format';
  import { library } from '../../stores/library.svelte';
  import Card from '../ui/Card.svelte';
  import PlaytimeHeatmap from './PlaytimeHeatmap.svelte';

  let active = $derived(library.stats.days.filter((day) => day.minutes > 0).length);
</script>

<h1>Stats</h1>
<div class="totals">
  <Card>
    <p class="muted">Past year</p>
    <p class="mono figure">{formatPlaytime(library.stats.totalMinutes)}</p>
  </Card>
  <Card>
    <p class="muted">Days played</p>
    <p class="mono figure">{active}</p>
  </Card>
</div>
<Card>
  <h2>Playtime</h2>
  <PlaytimeHeatmap days={library.stats.days} />
</Card>

<style>
  h1 {
    margin-bottom: 1rem;
  }

  h2 {
    margin-bottom: 0.75rem;
  }

  .totals {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(10rem, 100%), 1fr));
    gap: 0.75rem;
    margin-bottom: 0.75rem;
  }

  .figure {
    font-size: 1.375rem;
  }
</style>
