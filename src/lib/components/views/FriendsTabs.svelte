<script lang="ts">
  import type { FriendsTab } from '../../friends-logic';

  type Props = { value: FriendsTab; onchange: (next: FriendsTab) => void };

  let { value, onchange }: Props = $props();

  const TABS: { id: FriendsTab; label: string }[] = [
    { id: 'friends', label: 'Friends' },
    { id: 'devices', label: 'My devices' },
  ];

  /** Left and Right move to the neighbouring tab (and wrap); focus follows the selection. */
  function onkeydown(event: KeyboardEvent): void {
    const step = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0;
    if (step === 0) return;
    event.preventDefault();
    const at = TABS.findIndex((tab) => tab.id === value);
    const next = TABS[(at + step + TABS.length) % TABS.length];
    if (!next) return;
    onchange(next.id);
    document.getElementById(`friends-tab-${next.id}`)?.focus();
  }
</script>

<div class="tabs" role="tablist" aria-label="Friends or my devices" tabindex="-1" {onkeydown}>
  {#each TABS as tab (tab.id)}
    <button
      type="button"
      role="tab"
      id="friends-tab-{tab.id}"
      aria-controls="friends-panel"
      aria-selected={value === tab.id}
      tabindex={value === tab.id ? 0 : -1}
      onclick={() => onchange(tab.id)}
    >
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

  button[aria-selected='true'] {
    background: var(--bg-active);
    color: var(--text-primary);
  }
</style>
