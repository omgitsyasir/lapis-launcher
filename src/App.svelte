<script lang="ts">
  import { onMount } from 'svelte';
  import GameDetail from './lib/components/detail/GameDetail.svelte';
  import LibraryView from './lib/components/library/LibraryView.svelte';
  import SettingsModal from './lib/components/settings/SettingsModal.svelte';
  import ContextDrawer from './lib/components/shell/ContextDrawer.svelte';
  import LeftRail from './lib/components/shell/LeftRail.svelte';
  import TopBar from './lib/components/shell/TopBar.svelte';
  import ExtensionsView from './lib/components/views/ExtensionsView.svelte';
  import SavesView from './lib/components/views/SavesView.svelte';
  import StatsView from './lib/components/views/StatsView.svelte';
  import { library } from './lib/stores/library.svelte';
  import { ui } from './lib/stores/ui.svelte';
  import { theme } from './lib/theme/theme.svelte';

  // The open game wins; otherwise whatever is running tints the shell.
  let artwork = $derived.by(() => {
    if (!theme.settings.adaptArtwork) return null;
    const selected = ui.view.kind === 'game' ? library.find(ui.view.id) : undefined;
    return (selected ?? library.running)?.cover ?? null;
  });

  $effect(() => {
    void theme.setArtwork(artwork);
  });
  $effect(() => theme.apply());

  onMount(() => void library.load());
</script>

<div class="app">
  <LeftRail />
  <div class="center">
    <TopBar />
    <main>
      {#if library.error}
        <p role="alert">Could not load the library: {library.error}</p>
      {:else if !library.loaded}
        <p class="muted">Loading library…</p>
      {:else if ui.view.kind === 'library'}
        <LibraryView section={ui.view.section} />
      {:else if ui.view.kind === 'game'}
        {#key ui.view.id}
          <GameDetail id={ui.view.id} />
        {/key}
      {:else if ui.view.kind === 'saves'}
        <SavesView />
      {:else if ui.view.kind === 'stats'}
        <StatsView />
      {:else}
        <ExtensionsView />
      {/if}
    </main>
  </div>
  {#if ui.drawerOpen}
    <ContextDrawer />
  {/if}
</div>
<SettingsModal />

<style>
  .app {
    display: flex;
    height: 100%;
  }

  .center {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  main {
    flex: 1;
    overflow: auto;
    padding: 1.25rem;
  }
</style>
