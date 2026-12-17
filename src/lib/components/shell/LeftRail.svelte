<script lang="ts">
  import ChartColumn from 'lucide-svelte/icons/chart-column';
  import Clock from 'lucide-svelte/icons/clock';
  import Users from 'lucide-svelte/icons/users';
  import Download from 'lucide-svelte/icons/download';
  import HardDrive from 'lucide-svelte/icons/hard-drive';
  import LibraryBig from 'lucide-svelte/icons/library-big';
  import Maximize from 'lucide-svelte/icons/maximize';
  import Palette from 'lucide-svelte/icons/palette';
  import Puzzle from 'lucide-svelte/icons/puzzle';
  import Search from 'lucide-svelte/icons/search';
  import Save from 'lucide-svelte/icons/save';
  import logo from '../../assets/lapis-gem.svg';
  import { friends } from '../../stores/friends.svelte';
  import { library } from '../../stores/library.svelte';
  import { transfers } from '../../stores/transfers.svelte';
  import { ui, type Section } from '../../stores/ui.svelte';
  import { theme } from '../../theme/theme.svelte';
  import Button from '../ui/Button.svelte';
  import SidebarItem from '../ui/SidebarItem.svelte';
  import RailFooter from './RailFooter.svelte';

  let fullscreen = $state(false);

  function toggleFullscreen(): void {
    const request = document.fullscreenElement
      ? document.exitFullscreen()
      : document.documentElement.requestFullscreen();
    request.catch((error) => console.warn('Fullscreen unavailable', error));
  }

  const inSection = (section: Section) => ui.view.kind === 'library' && ui.view.section === section;
  const show = (section: Section) => ui.go({ kind: 'library', section });
</script>

<svelte:document onfullscreenchange={() => (fullscreen = !!document.fullscreenElement)} />

<nav class="rail" aria-label="Main">
  <header>
    <img class="logo" src={logo} alt="" width="24" height="24" />
    <span class="title">Lapis</span>
    <Button
      variant="ghost"
      size="sm"
      icon={Maximize}
      aria-label="Fullscreen / controller mode"
      title="Fullscreen / controller mode"
      aria-pressed={fullscreen}
      onclick={toggleFullscreen}
    />
    <Button
      variant="ghost"
      size="sm"
      icon={Palette}
      aria-label="Switch theme (current: {theme.preset.name})"
      title="Switch theme"
      onclick={() => theme.cyclePreset()}
    />
  </header>

  <h2>Library</h2>
  <SidebarItem
    icon={Search}
    label="Search"
    active={ui.view.kind === 'search'}
    onclick={() => ui.openSearch()}
  />
  <SidebarItem icon={Clock} label="Recent" active={inSection('recent')} onclick={() => show('recent')} />
  <SidebarItem
    icon={LibraryBig}
    label="Library"
    count={library.games.length}
    active={inSection('all')}
    onclick={() => show('all')}
  />
  <SidebarItem
    icon={HardDrive}
    label="Installed"
    count={library.installedCount}
    active={inSection('installed')}
    onclick={() => show('installed')}
  />
  <SidebarItem
    icon={Download}
    label="Transfers"
    count={transfers.active || undefined}
    onclick={() => ui.openDrawer('transfers')}
  />

  <h2>Tools</h2>
  <SidebarItem
    icon={Save}
    label="Saves & Profiles"
    active={ui.view.kind === 'saves'}
    onclick={() => ui.go({ kind: 'saves' })}
  />
  <SidebarItem
    icon={ChartColumn}
    label="Stats"
    active={ui.view.kind === 'stats'}
    onclick={() => ui.go({ kind: 'stats' })}
  />
  <SidebarItem
    icon={Puzzle}
    label="Extensions"
    active={ui.view.kind === 'extensions'}
    onclick={() => ui.go({ kind: 'extensions' })}
  />
  <SidebarItem
    icon={Users}
    label="Friends"
    count={friends.incomingCount || undefined}
    active={ui.view.kind === 'friends'}
    onclick={() => ui.go({ kind: 'friends' })}
  />

  <RailFooter />
</nav>

<style>
  .rail {
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
    gap: 0.125rem;
    width: 13.75rem;
    overflow-y: auto;
    padding: 0.75rem;
    /* Opaque where the blur is not supported, so text never sits on a see-through rail. */
    background: var(--bg-rail);
    border-right: 1px solid var(--border-subtle);
  }

  @supports (backdrop-filter: blur(1px)) or (-webkit-backdrop-filter: blur(1px)) {
    .rail {
      background: color-mix(in oklab, var(--bg-rail) 72%, transparent);
      backdrop-filter: blur(24px);
    }
  }

  header {
    display: flex;
    align-items: center;
    gap: 0.25rem;
  }

  .logo {
    width: 1.5rem;
    height: 1.5rem;
    flex-shrink: 0;
    margin-right: 0.25rem;
  }

  .title {
    flex: 1;
    font-family: var(--font-heading);
    font-size: 1.125rem;
    font-weight: 600;
  }

  h2 {
    margin: 0.875rem 0.625rem 0.25rem;
    color: var(--text-muted);
    font-size: 0.6875rem;
    font-weight: 600;
    letter-spacing: 0.0625rem;
    text-transform: uppercase;
  }

</style>
