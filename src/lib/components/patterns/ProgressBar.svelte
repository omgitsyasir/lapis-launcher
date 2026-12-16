<script module lang="ts">
  // Bars that have already filled once this session; they appear full from then on.
  const seen = new Set<string>();
</script>

<script lang="ts">
  import { untrack } from 'svelte';

  type Props = {
    /** 0..1. */
    value: number;
    label: string;
    /** Names this bar: the first time it appears it fills from zero, later times it is just there. */
    fillKey?: string;
  };

  let { value, label, fillKey }: Props = $props();

  const first = untrack(() => !!fillKey && !seen.has(fillKey));
  untrack(() => fillKey && seen.add(fillKey));

  const pct = $derived(Math.round(Math.min(1, Math.max(0, value)) * 100));
</script>

<div class="bar" role="progressbar" aria-label={label} aria-valuemin={0} aria-valuemax={100} aria-valuenow={pct}>
  <i class={[first && 'fill']} style:transform={`scaleX(${pct / 100})`}></i>
</div>

<style>
  .bar {
    height: 0.25rem;
    border-radius: 0.25rem;
    background: var(--border-subtle);
    overflow: hidden;
  }

  i {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: 0.25rem;
    background: var(--tone, var(--accent));
    transform-origin: left center;
  }

  /* Transform only; the durations are zero under reduced motion. */
  .fill {
    animation: fill var(--motion-slow) var(--ease-out) both;
  }

  @keyframes fill {
    from {
      transform: scaleX(0);
    }
  }
</style>
