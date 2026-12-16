<script lang="ts">
  import Monitor from 'lucide-svelte/icons/monitor';
  import Moon from 'lucide-svelte/icons/moon';
  import Sun from 'lucide-svelte/icons/sun';
  import type { IconComponent } from '../../../icon';
  import { theme } from '../../../theme/theme.svelte';
  import type { SchemeChoice } from '../../../theme/scheme';

  const CHOICES: { id: SchemeChoice; name: string; icon: IconComponent }[] = [
    { id: 'light', name: 'Light', icon: Sun },
    { id: 'dark', name: 'Dark', icon: Moon },
    { id: 'system', name: 'System', icon: Monitor },
  ];
</script>

<div class="seg" role="group" aria-label="Light or dark">
  {#each CHOICES as choice (choice.id)}
    {@const Icon = choice.icon}
    <button
      type="button"
      aria-pressed={theme.settings.scheme === choice.id}
      onclick={() => (theme.settings.scheme = choice.id)}
    >
      <Icon size="1rem" strokeWidth={1.5} aria-hidden="true" />
      {choice.name}
    </button>
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    padding: 0.1875rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-canvas);
  }

  button {
    display: inline-flex;
    align-items: center;
    gap: 0.4375rem;
    min-height: 1.875rem;
    padding: 0 0.75rem;
    border: 0;
    border-radius: calc(var(--radius-base) * 0.75);
    background: transparent;
    color: var(--text-muted);
    font-weight: 500;
  }

  button:hover {
    color: var(--text-primary);
  }

  button[aria-pressed='true'] {
    background: var(--bg-active);
    color: var(--text-primary);
  }
</style>
