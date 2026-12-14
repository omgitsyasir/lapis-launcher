<script lang="ts">
  import { details as store } from '../../stores/details.svelte';
  import { gameEdit } from '../../stores/game-edit.svelte';
  import { library } from '../../stores/library.svelte';
  import EditGameDialog from '../edit/EditGameDialog.svelte';
  import AchievementsTab from './AchievementsTab.svelte';
  import ActionBar from './ActionBar.svelte';
  import DetailTabs, { type TabId } from './DetailTabs.svelte';
  import { showDlcTab } from '../../dlc-logic';
  import DlcTab from './DlcTab.svelte';
  import HeroBand from './HeroBand.svelte';
  import MediaTab from './MediaTab.svelte';
  import VersionsTab from './VersionsTab.svelte';
  import OverviewTab from './OverviewTab.svelte';
  import SavesLaunchTab from './SavesLaunchTab.svelte';

  let { id }: { id: string } = $props();

  let game = $derived(library.find(id));
  let canonicalId = $derived(game?.canonicalId);
  let details = $derived((canonicalId && store.cache.get(canonicalId)) || null);
  let selected = $state<TabId>('overview');

  $effect(() => {
    if (canonicalId) void store.load(canonicalId);
  });

  // A tab with no data is not shown.
  let tabs = $derived.by(() => {
    const all: { id: TabId; label: string; show: boolean }[] = [
      { id: 'overview', label: 'Overview', show: true },
      { id: 'achievements', label: 'Achievements', show: !!details?.achievements.length },
      {
        id: 'media',
        label: 'Media',
        show: !!(details?.screenshots.length || details?.trailers.length),
      },
      {
        id: 'dlc',
        label: 'DLC',
        show: !!game && showDlcTab(details?.dlc.length ?? 0, game.dlc.length),
      },
      {
        id: 'versions',
        label: 'Versions',
        show: !!(game?.installDir || game?.version || game?.versionCheck),
      },
      { id: 'saves', label: 'Saves & Launch', show: true },
    ];
    return all.filter((tab) => tab.show);
  });
  let current = $derived(tabs.some((tab) => tab.id === selected) ? selected : 'overview');
</script>

{#if game}
  <article>
    <HeroBand {game} {details} />
    {#if gameEdit.openId === game.id}
      <EditGameDialog id={game.id} />
    {/if}
    <ActionBar {game} {details} />
    <DetailTabs {tabs} selected={current} onselect={(tab) => (selected = tab)} />
    <div class="panel" id="detail-panel" role="tabpanel" aria-labelledby="detail-tab-{current}">
      {#if current === 'achievements' && details}
        <AchievementsTab {details} />
      {:else if current === 'media' && details}
        <MediaTab {details} />
      {:else if current === 'dlc'}
        <DlcTab {game} {details} />
      {:else if current === 'versions'}
        <VersionsTab {game} />
      {:else if current === 'saves'}
        <SavesLaunchTab {game} {details} />
      {:else}
        <OverviewTab {game} {details} />
      {/if}
    </div>
  </article>
{:else}
  <p class="muted">That game is no longer in the library.</p>
{/if}

<style>
  .panel {
    display: grid;
    gap: 0.75rem;
  }
</style>
