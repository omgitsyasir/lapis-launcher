<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { PillTone } from '../../status';

  let { tone = 'neutral', children }: { tone?: PillTone; children: Snippet } = $props();
</script>

<span class={['pill', tone]}>{@render children()}</span>

<style>
  .pill {
    --tone: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    padding: 0.0625rem 0.5rem;
    border: 1px solid color-mix(in oklab, var(--tone) 40%, transparent);
    border-radius: 999px;
    background: color-mix(in oklab, var(--tone) 14%, var(--bg-surface));
    color: color-mix(in oklab, var(--tone) 55%, var(--text-primary));
    font-size: 0.75rem;
    font-weight: 500;
    white-space: nowrap;
  }

  .accent {
    --tone: var(--accent);
  }

  .installed {
    --tone: var(--status-installed);
  }

  .running {
    --tone: var(--status-running);
  }

  .warn {
    --tone: var(--status-warn);
  }

  .error {
    --tone: var(--status-error);
  }
</style>
