<script lang="ts">
  import Palette from 'lucide-svelte/icons/palette';
  import SlidersHorizontal from 'lucide-svelte/icons/sliders-horizontal';
  import UserRound from 'lucide-svelte/icons/user-round';
  import Gamepad2 from 'lucide-svelte/icons/gamepad-2';
  import ScrollText from 'lucide-svelte/icons/scroll-text';
  import Network from 'lucide-svelte/icons/network';
  import LibraryBig from 'lucide-svelte/icons/library-big';
  import Puzzle from 'lucide-svelte/icons/puzzle';
  import Cpu from 'lucide-svelte/icons/cpu';
  import Download from 'lucide-svelte/icons/download';
  import Save from 'lucide-svelte/icons/save';
  import Info from 'lucide-svelte/icons/info';
  import MessageSquare from 'lucide-svelte/icons/message-square';
  import X from 'lucide-svelte/icons/x';
  import { discord } from '../../stores/discord.svelte';
  import { identity } from '../../stores/identity.svelte';
  import { p2p } from '../../stores/p2p.svelte';
  import { processor } from '../../stores/processor.svelte';
  import { scripts } from '../../stores/scripts.svelte';
  import { ui } from '../../stores/ui.svelte';
  import PreviewPane from '../discord/PreviewPane.svelte';
  import Button from '../ui/Button.svelte';
  import AppearancePanel from './AppearancePanel.svelte';
  import AboutPanel from './AboutPanel.svelte';
  import DiscordPanel from './DiscordPanel.svelte';
  import GeneralPanel from './GeneralPanel.svelte';
  import IdentityPanel from './IdentityPanel.svelte';
  import MiniPreview from './MiniPreview.svelte';
  import P2pPanel from './P2pPanel.svelte';
  import PlayPanel from './PlayPanel.svelte';
  import ProcessorPanel from './ProcessorPanel.svelte';
  import ProvidersPanel from './ProvidersPanel.svelte';
  import SavesPanel from './SavesPanel.svelte';
  import ScriptsPanel from './ScriptsPanel.svelte';

  const sections = [
    { id: 'appearance', icon: Palette, label: 'Appearance', keywords: 'theme preset accent color artwork radius scale font' },
    { id: 'general', icon: SlidersHorizontal, label: 'General', keywords: 'startup start page drawer achievements trailers' },
    { id: 'identity', icon: UserRound, label: 'Identity', keywords: 'steam id account name language emulator fake' },
    { id: 'play', icon: Gamepad2, label: 'Play', keywords: 'hud overlay companion suspend resume hotkey' },
    { id: 'processor', icon: Cpu, label: 'Executable Processor', keywords: 'executable processor tool exe args output pattern timeout patch' },
    { id: 'scripts', icon: ScrollText, label: 'Scripts', keywords: 'scripts hooks pre-launch post-exit powershell cmd shell' },
    { id: 'p2p', icon: Network, label: 'P2P', keywords: 'peer friends pairing p2p device' },
    { id: 'library', icon: LibraryBig, label: 'Library', keywords: 'folders games scan' },
    { id: 'extensions', icon: Puzzle, label: 'Extensions', keywords: 'providers metadata steam api key' },
    { id: 'downloads', icon: Download, label: 'Downloads', keywords: 'bandwidth transfers' },
    { id: 'saves', icon: Save, label: 'Saves', keywords: 'cloud snapshots profiles emulator per game shared' },
    { id: 'discord', icon: MessageSquare, label: 'Discord', keywords: 'discord presence rich status privacy activity' },
    { id: 'about', icon: Info, label: 'About', keywords: 'version update updates release' },
  ];

  let dialog = $state<HTMLDialogElement>();
  let searchInput = $state<HTMLInputElement>();
  let query = $state('');
  let current = $state('appearance');
  let opener: HTMLElement | null = null;

  let matches = $derived(
    sections
      .filter((s) => s.id !== 'discord' || discord.available)
      .filter((s) => `${s.label} ${s.keywords}`.toLowerCase().includes(query.trim().toLowerCase())),
  );
  let title = $derived(sections.find((s) => s.id === current)?.label ?? '');

  // Something elsewhere asked for the Identity section.
  $effect(() => {
    if (!identity.wanted) return;
    identity.wanted = false;
    current = 'identity';
    query = '';
  });

  // Likewise for the Executable Processor.
  $effect(() => {
    if (!processor.wanted) return;
    processor.wanted = false;
    current = 'processor';
    query = '';
  });

  // Likewise for Scripts.
  $effect(() => {
    if (!scripts.wanted) return;
    scripts.wanted = false;
    current = 'scripts';
    query = '';
  });

  // Likewise for P2P.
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
    <div class="layout" class:with-preview={current === 'appearance'}
      class:with-wide-preview={current === 'discord'}>
      <nav aria-label="Settings sections">
        <input
          bind:this={searchInput}
          bind:value={query}
          type="text"
          placeholder="Search settings ( / )"
          aria-label="Search settings"
        />
        {#each matches as section (section.id)}
          <Button
            variant="ghost"
            icon={section.icon}
            aria-current={current === section.id ? 'page' : undefined}
            onclick={() => (current = section.id)}
          >
            {section.label}
          </Button>
        {:else}
          <p class="muted">No matching settings.</p>
        {/each}
      </nav>
      <section aria-labelledby="settings-title">
        <header>
          <h2 id="settings-title">{title}</h2>
          <Button variant="ghost" icon={X} aria-label="Close settings" onclick={() => dialog?.close()} />
        </header>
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
        {:else if current === 'p2p'}
          <P2pPanel />
        {:else if current === 'saves'}
          <SavesPanel />
        {:else if current === 'discord'}
          <DiscordPanel />
        {:else if current === 'about'}
          <AboutPanel />
        {:else}
          <p class="muted">{title} settings are not available yet.</p>
        {/if}
      </section>
      {#if current === 'appearance'}
        <aside aria-label="Live preview">
          <MiniPreview />
        </aside>
      {:else if current === 'discord'}
        <aside aria-label="Live preview">
          <PreviewPane settings={discord.defaults} />
        </aside>
      {/if}
    </div>
  {/if}
</dialog>

<style>
  dialog {
    width: min(60rem, 100vw - 2rem);
    max-width: none;
    height: min(40rem, 100vh - 2rem);
    max-height: none;
    margin: auto;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
    overflow: hidden;
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  .layout {
    display: grid;
    grid-template-columns: minmax(0, 11rem) minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    height: 100%;
  }

  .layout.with-preview {
    grid-template-columns: minmax(0, 11rem) minmax(0, 1fr) minmax(0, 15rem);
  }

  .layout.with-wide-preview {
    grid-template-columns: minmax(0, 11rem) minmax(0, 1fr) minmax(0, 18rem);
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    overflow-x: hidden;
    overflow-y: auto;
    padding: 0.75rem;
    border-right: 1px solid var(--border-subtle);
  }

  nav input {
    width: 100%;
    margin-bottom: 0.5rem;
  }

  nav :global(.button) {
    justify-content: flex-start;
    min-width: 0;
    padding-block: 0.25rem;
    text-align: left;
    white-space: normal;
  }

  nav :global(.button[aria-current='page']) {
    background: var(--bg-active);
    color: var(--text-primary);
  }

  section {
    overflow-y: auto;
    padding: 0.75rem 1rem 1rem;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  aside {
    overflow-y: auto;
    padding: 0.75rem;
    border-left: 1px solid var(--border-subtle);
  }
</style>
