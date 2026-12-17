<script lang="ts">
  import { emulator } from '../../stores/emulator.svelte';
  import { provideDrafts } from '../../tab-drafts.svelte';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import SaveBar from '../patterns/SaveBar.svelte';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import ActionsEditor from './ActionsEditor.svelte';
  import EmulatorSavesRow from './EmulatorSavesRow.svelte';
  import EmulatorSection from './EmulatorSection.svelte';
  import ProcessorSection from './ProcessorSection.svelte';
  import SaveHistory from './SaveHistory.svelte';
  import SavePanel from './SavePanel.svelte';
  import SaveRulesEditor from './SaveRulesEditor.svelte';
  import StoreSaveInfo from './StoreSaveInfo.svelte';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();

  // The editors below register their unsaved parts here; one bar saves or discards them all.
  const drafts = provideDrafts(() => game.id);
  let root = $state<HTMLElement>();
  let dock = $state<HTMLElement>();

  /** Runs a bar action; if focus was on the bar, which goes inert, it moves to the tab. */
  async function settle(work: () => void | Promise<void>): Promise<void> {
    const had = !!dock?.contains(document.activeElement);
    await work();
    if (had && !drafts.dirty) root?.focus();
  }
  let bound = $derived(emulator.status.get(game.id)?.binding != null);
</script>

<!-- Order, top to bottom by how often it matters: snapshots, the history across devices, then where saves are found, then
     the emulator's own saves, then the store's list. LAUNCHING: what Play runs, the emulator,
     the Processor, then the store's profiles. -->
<div class="tab" tabindex="-1" aria-label="Saves and launch" bind:this={root}>
  <SettingsSection title="Saves">
    <SavePanel {game} />
    <SaveHistory {game} />
    <SaveRulesEditor {game} />
    {#if bound}<EmulatorSavesRow {game} />{/if}
    {#if details}<StoreSaveInfo {details} kind="saves" />{/if}
  </SettingsSection>
  <SettingsSection title="Launching">
    <ActionsEditor {game} />
    <EmulatorSection {game} />
    <ProcessorSection {game} />
    {#if details}<StoreSaveInfo {details} kind="launch" />{/if}
  </SettingsSection>
  <!-- A strip stuck to the bottom of the scroll area, so the bar springs up at the
       window's edge however far the tab is scrolled. -->
  <div class="dock" bind:this={dock}>
    <SaveBar
      dirty={drafts.dirty}
      busy={drafts.busy}
      saveDisabled={drafts.blocked}
      message={drafts.blocked ? 'Close the game to save your changes' : 'You have unsaved changes'}
      onsave={() => void settle(() => drafts.save())}
      ondiscard={() => void settle(() => drafts.discard())}
    />
  </div>
</div>

<style>
  .tab:focus {
    outline: none;
  }

  /* Its height is the bar's reserve: none while hidden, room for the bar while shown. */
  .dock {
    position: sticky;
    bottom: 0;
  }
</style>
