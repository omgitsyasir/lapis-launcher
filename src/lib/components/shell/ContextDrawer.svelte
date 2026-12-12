<script lang="ts">
  import { ui, type DrawerTab } from '../../stores/ui.svelte';
  import LogsTab from '../drawer/LogsTab.svelte';
  import SavesTab from '../drawer/SavesTab.svelte';
  import TransfersTab from '../drawer/TransfersTab.svelte';

  const tabs: { id: DrawerTab; label: string }[] = [
    { id: 'transfers', label: 'Transfers' },
    { id: 'saves', label: 'Saves' },
    { id: 'logs', label: 'Logs' },
  ];
  const buttons: HTMLButtonElement[] = $state([]);

  function onkeydown(event: KeyboardEvent, index: number): void {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const next = (index + step + tabs.length) % tabs.length;
    ui.drawerTab = tabs[next]!.id;
    buttons[next]?.focus();
  }
</script>

<aside class="drawer" aria-label="Activity">
  <div role="tablist" aria-label="Activity">
    {#each tabs as tab, index (tab.id)}
      <button
        bind:this={buttons[index]}
        type="button"
        role="tab"
        id="tab-{tab.id}"
        aria-selected={ui.drawerTab === tab.id}
        aria-controls="drawer-panel"
        tabindex={ui.drawerTab === tab.id ? 0 : -1}
        onclick={() => (ui.drawerTab = tab.id)}
        onkeydown={(event) => onkeydown(event, index)}
      >
        {tab.label}
      </button>
    {/each}
  </div>
  <div class="panel" role="tabpanel" id="drawer-panel" aria-labelledby="tab-{ui.drawerTab}">
    {#if ui.drawerTab === 'transfers'}
      <TransfersTab />
    {:else if ui.drawerTab === 'saves'}
      <SavesTab />
    {:else}
      <LogsTab />
    {/if}
  </div>
</aside>

<style>
  .drawer {
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
    width: clamp(13rem, 26vw, 18rem);
    min-height: 0;
    background: var(--bg-rail);
    border-left: 1px solid var(--border-subtle);
  }

  [role='tablist'] {
    display: flex;
    gap: 0.125rem;
    padding: 0.625rem 0.5rem 0;
    border-bottom: 1px solid var(--border-subtle);
  }

  [role='tab'] {
    flex: 1 1 auto;
    min-width: 0;
    padding: 0.375rem 0.25rem;
    border-bottom: 2px solid transparent;
    color: var(--text-secondary);
  }

  [role='tab']:hover {
    color: var(--text-primary);
  }

  [role='tab'][aria-selected='true'] {
    border-bottom-color: var(--accent);
    color: var(--text-primary);
  }

  .panel {
    flex: 1;
    overflow-y: auto;
    padding: 0.75rem;
  }
</style>
