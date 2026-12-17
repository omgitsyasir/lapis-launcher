<script lang="ts">
  import { onMount } from 'svelte';
  import Card from './lib/components/ui/Card.svelte';
  import GameDetail from './lib/components/detail/GameDetail.svelte';
  import LibraryView from './lib/components/library/LibraryView.svelte';
  import SettingsModal from './lib/components/settings/SettingsModal.svelte';
  import ContextDrawer from './lib/components/shell/ContextDrawer.svelte';
  import LeftRail from './lib/components/shell/LeftRail.svelte';
  import SetupHost from './lib/components/setup/SetupHost.svelte';
  import ApproveJoinDialog from './lib/components/welcome/ApproveJoinDialog.svelte';
  import IdentityNotices from './lib/components/welcome/IdentityNotices.svelte';
  import MigrationDialog from './lib/components/welcome/MigrationDialog.svelte';
  import WelcomeGate from './lib/components/welcome/WelcomeGate.svelte';
  import WelcomeWizard from './lib/components/welcome/WelcomeWizard.svelte';
  import ToastHost from './lib/components/shell/ToastHost.svelte';
  import ConflictDialog from './lib/components/sync/ConflictDialog.svelte';
  import TopBar from './lib/components/shell/TopBar.svelte';
  import FriendsView from './lib/components/views/FriendsView.svelte';
  import ExtensionsView from './lib/components/views/ExtensionsView.svelte';
  import SavesView from './lib/components/views/SavesView.svelte';
  import SearchView from './lib/components/views/SearchView.svelte';
  import StatsView from './lib/components/views/StatsView.svelte';
  import { startEngine } from './lib/stores/engine-events';
  import { friends } from './lib/stores/friends.svelte';
  import { joinApproval } from './lib/stores/join-approval.svelte';
  import { library } from './lib/stores/library.svelte';
  import { p2p } from './lib/stores/p2p.svelte';
  import { storeIdMigration } from './lib/stores/store-id-migration.svelte';
  import { ui } from './lib/stores/ui.svelte';
  import { userIdentity } from './lib/stores/user-identity.svelte';
  import { theme } from './lib/theme/theme.svelte';

  // Only the open game's art colours the window; elsewhere it fades back to the preset.
  let artwork = $derived.by(() => {
    if (!theme.settings.adaptArtwork || ui.view.kind !== 'game') return null;
    const game = library.find(ui.view.id);
    return game?.cover ?? game?.header ?? null;
  });

  $effect(() => {
    void theme.setArtwork(artwork);
  });
  $effect(() => theme.apply());
  // The wizard stays open once shown, even as the identity appears under it.
  $effect(() => {
    if (userIdentity.gate === 'wizard') userIdentity.open();
  });

  onMount(() => {
    void startEngine();
    void p2p.start();
    void userIdentity.load().then(() => {
      void joinApproval.refresh();
      void storeIdMigration.restore();
      void friends.start();
    });
  });
</script>

<svelte:window
  onkeydown={(event) => {
    if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === 'k') {
      event.preventDefault();
      ui.openSearch();
    }
  }}
/>

<div class="art" aria-hidden="true"></div>
<div class="app">
  <LeftRail />
  <div class="center">
    <TopBar />
    <WelcomeGate />
    <IdentityNotices />
    <main>
      {#if library.error}
        <div role="alert">
          <Card>
            <h1>The engine is not available</h1>
            <p>{library.error.message}</p>
            <p class="mono muted">{library.error.code}</p>
          </Card>
        </div>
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
      {:else if ui.view.kind === 'friends'}
        <FriendsView />
      {:else if ui.view.kind === 'search'}
        <SearchView />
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
<ToastHost />
<ConflictDialog />
<SetupHost />
{#if userIdentity.wizardOpen}
  <WelcomeWizard />
{/if}
{#if joinApproval.current}
  <ApproveJoinDialog request={joinApproval.current} />
{/if}
{#if storeIdMigration.dialogOpen && storeIdMigration.pending}
  <MigrationDialog />
{/if}

<style>
  /* Full window, under the rail and content, over the canvas. */
  .art {
    position: fixed;
    inset: 0;
    z-index: 0;
    pointer-events: none;
    background: var(--art-layer) no-repeat;
  }

  .app {
    position: relative;
    z-index: 1;
    display: flex;
    height: 100%;
  }

  .center {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    background: var(--ambient-layer) no-repeat;
  }

  main {
    flex: 1;
    overflow: auto;
    padding: 1.25rem;
  }
</style>
