<script lang="ts">
  import type { BarSegment } from '../../storage-logic';

  type Props = {
    segments: BarSegment[];
    /** Token name per category, e.g. `--tone-blue`. */
    colors: Record<string, string>;
    label: string;
  };

  let { segments, colors, label }: Props = $props();
</script>

<div class="bar" role="img" aria-label={label}>
  {#each segments as segment (segment.category)}
    <i style:flex-grow={segment.percent} style:background="var({colors[segment.category]})"></i>
  {/each}
</div>

<style>
  .bar {
    display: flex;
    gap: 2px;
    height: 0.75rem;
    overflow: hidden;
    border-radius: 999px;
    background: var(--bg-hover);
  }

  i {
    flex-basis: 0;
    min-width: 0;
  }
</style>
