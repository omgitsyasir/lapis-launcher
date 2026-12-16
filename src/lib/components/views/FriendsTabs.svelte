<script lang="ts">
  import type { FriendsTab } from '../../friends-logic';

  type Props = { value: FriendsTab; onchange: (next: FriendsTab) => void };

  let { value, onchange }: Props = $props();

  const TABS: { id: FriendsTab; label: string }[] = [
    { id: 'friends', label: 'Friends' },
    { id: 'devices', label: 'My devices' },
  ];
</script>

<div class="tabs" role="group" aria-label="Friends or my devices">
  {#each TABS as tab (tab.id)}
    <button type="button" aria-pressed={value === tab.id} onclick={() => onchange(tab.id)}>
      {tab.label}
    </button>
  {/each}
</div>

<style>
  .tabs {
    display: inline-flex;
    gap: 2px;
    padding: 2px;
    margin-bottom: var(--space-4);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.9);
  }

  button {
    min-height: 1.75rem;
    padding: 0 var(--space-4);
    border: 0;
    border-radius: calc(var(--radius-base) * 0.7);
    background: transparent;
    color: var(--text-secondary);
    font-weight: 500;
    transition: background-color var(--motion-fast) ease;
  }

  button:hover {
    background: var(--bg-hover);
  }

  button[aria-pressed='true'] {
    background: var(--bg-active);
    color: var(--text-primary);
  }
</style>
