<script lang="ts">
  import RotateCcw from 'lucide-svelte/icons/rotate-ccw';
  import X from 'lucide-svelte/icons/x';
  import { discord } from '../../stores/discord.svelte';
  import { identity } from '../../stores/identity.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import { processor } from '../../stores/processor.svelte';
  import { scripts } from '../../stores/scripts.svelte';
  import { sync } from '../../stores/sync.svelte';
  import { ui } from '../../stores/ui.svelte';
  import { theme } from '../../theme/theme.svelte';
  import PreviewPane from '../discord/PreviewPane.svelte';
  import Button from '../ui/Button.svelte';
  import AppearancePanel from './AppearancePanel.svelte';
  import AboutPanel from './AboutPanel.svelte';
  import DiscordPanel from './DiscordPanel.svelte';
  import DownloadsPanel from './DownloadsPanel.svelte';
  import GeneralPanel from './GeneralPanel.svelte';
  import IdentityPanel from './IdentityPanel.svelte';
  import LibraryPanel from './LibraryPanel.svelte';
  import MiniPreview from './MiniPreview.svelte';
  import P2pPanel from './P2pPanel.svelte';
  import PlayPanel from './PlayPanel.svelte';
  import ProcessorPanel from './ProcessorPanel.svelte';
  import ProvidersPanel from './ProvidersPanel.svelte';
  import SavesPanel from './SavesPanel.svelte';
  import ScriptsPanel from './ScriptsPanel.svelte';
  import StoragePanel from './StoragePanel.svelte';
  import SyncPanel from './SyncPanel.svelte';
  import SettingsNav from './SettingsNav.svelte';
  import { SECTIONS } from './settings-sections';

  let dialog = $state<HTMLDialogElement>();
  let searchInput = $state<HTMLInputElement>();
  let query = $state('');
  let current = $state('appearance');
  let opener: HTMLElement | null = null;

  let matches = $derived(
    SECTIONS
      .filter((s) => s.id !== 'discord' || discord.available)
      .filter((s) => `${s.label} ${s.keywords}`.toLowerCase().includes(query.trim().toLowerCase())),
  );
  let active = $derived(SECTIONS.find((s) => s.id === current));
  let preview = $derived(active?.preview);

  // Something elsewhere asked for one of these sections.
  $effect(() => {
    if (!identity.wanted) return;
    identity.wanted = false;
    current = 'identity';
    query = '';
  });

  $effect(() => {
    if (!processor.wanted) return;
    processor.wanted = false;
    current = 'processor';
    query = '';
  });

  $effect(() => {
    if (!scripts.wanted) return;
    scripts.wanted = false;
    current = 'scripts';
    query = '';
  });

  $effect(() => {
    if (!sync.settingsWanted) return;
    sync.settingsWanted = false;
    current = 'sync';
    query = '';
  });

  $effect(() => {
    if (!p2p.settingsWanted) return;
    p2p.settingsWanted = false;
    current = 'p2p';
    query = '';
  });

  $effect(() => {
    if (!dialog) return;
    if (ui.settingsOpen && !dialog.open) {
      opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      dialog.showModal();
    } else if (!ui.settingsOpen && dialog.open) {
      dialog.close();
    }
  });

  function onclose(): void {
    ui.settingsOpen = false;
    query = '';
    opener?.focus();
  }

  function onkeydown(event: KeyboardEvent): void {
    if (!ui.settingsOpen || event.key !== '/') return;
    event.preventDefault();
    searchInput?.focus();
  }
</script>

<svelte:window {onkeydown} />

<dialog bind:this={dialog} {onclose} aria-label="Settings">
  {#if ui.settingsOpen}
    <div class="layout" class:with-preview={preview !== undefined}>
      <SettingsNav
        sections={matches}
        {current}
        bind:query
        bind:searchInput
        onselect={(id) => (current = id)}
      />
      <section aria-labelledby="settings-title">
        <header>
          <div>
            <h2 id="settings-title">{active?.label ?? ''}</h2>
            {#if active}<p class="muted">{active.subtitle}</p>{/if}
          </div>
          <Button variant="ghost" icon={X} aria-label="Close settings" onclick={() => dialog?.close()} />
        </header>
        <div class="scroll">
          {#key current}
            <div class="page">
              {#if current === 'appearance'}
                <AppearancePanel />
              {:else if current === 'extensions'}
                <ProvidersPanel />
              {:else if current === 'general'}
                <GeneralPanel />
              {:else if current === 'identity'}
                <IdentityPanel />
              {:else if current === 'play'}
                <PlayPanel />
              {:else if current === 'processor'}
                <ProcessorPanel />
              {:else if current === 'scripts'}
                <ScriptsPanel />
              {:else if current === 'sync'}
                <SyncPanel />
              {:else if current === 'p2p'}
                <P2pPanel />
              {:else if current === 'saves'}
                <SavesPanel />
              {:else if current === 'discord'}
                <DiscordPanel />
              {:else if current === 'library'}
                <LibraryPanel />
              {:else if current === 'downloads'}
                <DownloadsPanel />
              {:else if current === 'about'}
                <AboutPanel />
              {:else if current === 'storage'}
                <StoragePanel onnavigate={(id) => (current = id)} onclose={() => dialog?.close()} />
              {/if}
            </div>
          {/key}
        </div>
      </section>
      {#if preview === 'mini'}
        <aside aria-label="Live preview">
          <MiniPreview />
          <div class="reset">
            <Button icon={RotateCcw} onclick={() => theme.reset()}>Reset appearance</Button>
            <p class="hint">Drops colour, roundness and font changes. Keeps the theme.</p>
          </div>
        </aside>
      {:else if preview === 'discord'}
        <aside aria-label="Live preview">
          <PreviewPane settings={discord.defaults} />
        </aside>
      {/if}
    </div>
  {/if}
</dialog>

<style>
  dialog {
    width: min(72rem, 100vw - 2rem);
    max-width: none;
    height: min(48rem, 100vh - 2rem);
    max-height: none;
    margin: auto;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 1.4);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
    overflow: hidden;
  }

  dialog[open] {
    animation: open var(--motion-base) var(--ease-out);
  }

  dialog[open]::backdrop {
    animation: fade var(--motion-base) var(--ease-standard);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  .layout {
    display: grid;
    grid-template-columns: 15rem minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    height: 100%;
  }

  .layout.with-preview {
    grid-template-columns: 15rem minmax(0, 1fr) 25rem;
  }

  section {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-5) var(--space-3);
    border-bottom: 1px solid var(--border-subtle);
  }

  header h2 {
    margin: 0;
    font-size: 1.1875rem;
  }

  header p {
    margin: var(--space-1) 0 0;
    font-size: 0.8125rem;
  }

  .scroll {
    flex: 1;
    overflow-y: auto;
    padding: var(--space-5) var(--space-5) var(--space-6);
  }

  .page {
    animation: page var(--motion-base) var(--ease-out);
  }

  aside {
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    padding: var(--space-4) var(--space-5);
    border-left: 1px solid var(--border-subtle);
  }

  .reset {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    margin-top: auto;
    padding-top: var(--space-4);
  }

  @keyframes open {
    from {
      opacity: 0;
      transform: scale(0.98);
    }
  }

  @keyframes fade {
    from {
      opacity: 0;
    }
  }

  @keyframes page {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    dialog[open],
    dialog[open]::backdrop,
    .page {
      animation: none;
    }
  }
</style>
