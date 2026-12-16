<script lang="ts">
  import { onMount } from 'svelte';
  import { formatPlaytime } from '../../format';
  import { dayTotals, validDevice } from '../../playtime-map';
  import { library } from '../../stores/library.svelte';
  import { sync } from '../../stores/sync.svelte';
  import type { PlaytimeDay } from '../../types';
  import Card from '../ui/Card.svelte';
  import PlaytimeHeatmap from './PlaytimeHeatmap.svelte';
  import StatsDevicePicker from './StatsDevicePicker.svelte';

  /** One device's days, when the picker chose one; `null` is every device. */
  let device = $state<string | null>(null);
  let own = $state<{ device: string; days: PlaytimeDay[] | null } | null>(null);
  let unread = $derived(device !== null && own?.device === device && own.days === null);
  let days = $derived(
    device === null ? (library.days ?? []) : own?.device === device ? (own.days ?? []) : [],
  );
  let totals = $derived(dayTotals(days));
  let pastYear = $derived(totals.minutes);
  let active = $derived(totals.active);

  onMount(() => void sync.start());

  // A device that left the list no longer has a picker entry: back to every device.
  $effect(() => {
    const kept = validDevice(device, sync.devices);
    if (kept !== device) device = kept;
  });

  // Reads the chosen device's days; an answer that arrives after another choice is dropped.
  $effect(() => {
    const chosen = device;
    if (chosen === null) return;
    void library.daysFor(chosen).then((read) => {
      if (device === chosen) own = { device: chosen, days: read };
    });
  });
  let played = $derived(
    library.games
      .filter((game) => game.playtimeMinutes > 0)
      .sort((a, b) => b.playtimeMinutes - a.playtimeMinutes),
  );
</script>

<h1>Stats</h1>
<StatsDevicePicker bind:value={device} />
<div class="stack">
  <div class="totals">
    {#if device === null}
      <Card>
        <p class="muted">All time</p>
        <p class="mono figure">{formatPlaytime(library.totalMinutes)}</p>
      </Card>
    {/if}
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
    <p class="muted note">Lifetime playtime across all devices.</p>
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
  {#if library.days === null || unread}
    <p class="muted">Daily history could not be read.</p>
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

  .note {
    margin-bottom: var(--space-2);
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
