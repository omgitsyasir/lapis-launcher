<script lang="ts">
  import RotateCcw from 'lucide-svelte/icons/rotate-ccw';
  import type { Snippet } from 'svelte';
  import Button from '../ui/Button.svelte';

  type Props = { label: string; id?: string; overridden?: boolean; onreset?: () => void; children: Snippet };

  let { label, id, overridden = false, onreset, children }: Props = $props();
</script>

<div class="row">
  <label for={id}>{label}</label>
  <div class="field">
    {@render children()}
    {#if overridden && onreset}
      <Button
        variant="ghost"
        size="sm"
        icon={RotateCcw}
        title="Reset to provider"
        aria-label="Reset {label} to provider"
        onclick={onreset}
      />
    {/if}
  </div>
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: 8.5rem minmax(0, 1fr);
    align-items: start;
    gap: 0.75rem;
  }

  label {
    padding-top: 0.375rem;
    color: var(--text-secondary);
  }

  .field {
    display: flex;
    align-items: flex-start;
    gap: 0.375rem;
    min-width: 0;
  }

  .field > :global(:not(.button, .toggle)) {
    flex: 1;
    min-width: 0;
  }
</style>
