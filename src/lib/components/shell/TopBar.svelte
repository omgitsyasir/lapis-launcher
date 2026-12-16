<script lang="ts">
  import ChevronLeft from 'lucide-svelte/icons/chevron-left';
  import Eye from 'lucide-svelte/icons/eye';
  import EyeOff from 'lucide-svelte/icons/eye-off';
  import ChevronRight from 'lucide-svelte/icons/chevron-right';
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import PanelRight from 'lucide-svelte/icons/panel-right';
  import { library } from '../../stores/library.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';

  // Searching or filtering from another view brings the grid into sight.
  function revealLibrary(): void {
    if (ui.view.kind !== 'library') ui.go({ kind: 'library', section: 'all' });
  }
</script>

<header class="bar">
  <Button variant="ghost" icon={ChevronLeft} aria-label="Back" disabled={!ui.canBack} onclick={() => ui.back()} />
  <Button
    variant="ghost"
    icon={ChevronRight}
    aria-label="Forward"
    disabled={!ui.canForward}
    onclick={() => ui.forward()}
  />
  <div class="search">
    <input
      type="search"
      placeholder="Search library"
      aria-label="Search library"
      aria-keyshortcuts="Control+K"
      bind:value={ui.search}
      oninput={revealLibrary}
    />
    <kbd aria-hidden="true">Ctrl K</kbd>
  </div>
  <select aria-label="Filter games" bind:value={ui.filter} onchange={revealLibrary}>
    <option value="any">All states</option>
    <option value="installed">Installed</option>
    <option value="not_installed">Not installed</option>
    <option value="attention">Needs attention</option>
    <option value="favorites">Favorites</option>
  </select>
  <select aria-label="Sort games" bind:value={ui.sort} onchange={revealLibrary}>
    <option value="default">Default order</option>
    <option value="title">Title</option>
    <option value="playtime">Most played</option>
    <option value="recent">Last played</option>
  </select>
  <Button
    variant="ghost"
    icon={ui.showHidden ? Eye : EyeOff}
    aria-label="Show hidden games"
    aria-pressed={ui.showHidden}
    onclick={() => (ui.showHidden = !ui.showHidden)}
  />
  {#if library.isPreviewData}
    <Pill tone="accent">Preview data</Pill>
  {/if}
  <Button
    variant="ghost"
    icon={RefreshCw}
    aria-label="Sync now"
    title="Sync is not set up yet"
    disabled
  />
  <Button
    variant="ghost"
    icon={PanelRight}
    aria-label="Activity drawer"
    aria-expanded={ui.drawerOpen}
    onclick={() => (ui.drawerOpen = !ui.drawerOpen)}
  />
</header>

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    padding: 0.625rem 1rem;
    border-bottom: 1px solid var(--border-subtle);
  }

  .search {
    position: relative;
    flex: 1 1 8rem;
    min-width: 0;
  }

  .search input {
    width: 100%;
    padding-right: 4.25rem;
  }

  kbd {
    position: absolute;
    top: 50%;
    right: 0.625rem;
    transform: translateY(-50%);
    padding: 0 0.375rem;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: 0.6875rem;
    pointer-events: none;
  }
</style>
