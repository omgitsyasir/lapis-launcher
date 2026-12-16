<script lang="ts">
  import { formatDate, formatPlaytime } from '../../format';
  import type { PlaytimeDay } from '../../types';

  let { days }: { days: PlaytimeDay[] } = $props();

  /** Accent share per intensity level, from no play to a long session. */
  const LEVELS = [0, 25, 50, 75, 100];
  const level = (minutes: number) => (minutes === 0 ? 0 : Math.min(4, 1 + Math.floor(minutes / 60)));
  const fill = (step: number) =>
    `color-mix(in oklab, var(--accent) ${LEVELS[step]}%, var(--bg-active))`;

  // Blank cells push the first day onto its weekday row (Monday first).
  let offset = $derived(days[0] ? (new Date(days[0].date).getUTCDay() + 6) % 7 : 0);
  let months = $derived.by(() => {
    const totals = new Map<string, number>();
    for (const day of days) {
      const month = day.date.slice(0, 7);
      totals.set(month, (totals.get(month) ?? 0) + day.minutes);
    }
    return [...totals];
  });
</script>

<div class="scroll">
  <div class="grid" role="img" aria-label="Daily playtime heatmap for the past year">
    {#each { length: offset } as _}
      <span></span>
    {/each}
    {#each days as day (day.date)}
      <span
        class="cell"
        style:background={fill(level(day.minutes))}
        title="{formatDate(day.date)}: {formatPlaytime(day.minutes)}"
      ></span>
    {/each}
  </div>
</div>

<p class="legend muted" aria-hidden="true">
  Less
  {#each LEVELS as _, step}
    <span class="cell" style:background={fill(step)}></span>
  {/each}
  More
</p>

<ul class="sr-only" aria-label="Playtime by month">
  {#each months as [month, minutes] (month)}
    <li>{month}: {formatPlaytime(minutes)}</li>
  {/each}
</ul>

<style>
  .scroll {
    overflow-x: auto;
    padding-bottom: 0.25rem;
  }

  .grid {
    display: grid;
    grid-auto-flow: column;
    grid-template-rows: repeat(7, auto);
    grid-auto-columns: minmax(0.6875rem, 1fr);
    gap: 0.1875rem;
    width: 100%;
    max-width: 72rem;
  }

  .grid .cell {
    width: 100%;
    height: auto;
    aspect-ratio: 1;
  }

  .cell {
    display: inline-block;
    width: 0.6875rem;
    height: 0.6875rem;
    border-radius: min(var(--radius-base), 0.1875rem);
  }

  .legend {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    margin-top: 0.5rem;
    font-size: 0.75rem;
  }
</style>
