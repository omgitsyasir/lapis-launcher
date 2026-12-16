<script lang="ts">
  import FileCog from 'lucide-svelte/icons/file-cog';
  import HardDrive from 'lucide-svelte/icons/hard-drive';
  import Image from 'lucide-svelte/icons/image';
  import Info from 'lucide-svelte/icons/info';
  import Link from 'lucide-svelte/icons/link';
  import ScrollText from 'lucide-svelte/icons/scroll-text';
  import SlidersHorizontal from 'lucide-svelte/icons/sliders-horizontal';
  import Trophy from 'lucide-svelte/icons/trophy';
  import type { EditTab } from '../../edit-logic';
  import type { IconComponent } from '../../icon';
  import Button from '../ui/Button.svelte';

  type Props = { selected: EditTab; onselect: (tab: EditTab) => void; achievements?: boolean; configs?: boolean };

  const TABS: { id: EditTab; label: string; icon: IconComponent }[] = [
    { id: 'general', label: 'General', icon: Info },
    { id: 'advanced', label: 'Advanced', icon: SlidersHorizontal },
    { id: 'media', label: 'Media', icon: Image },
    { id: 'links', label: 'Links', icon: Link },
    { id: 'install', label: 'Installation & Launch', icon: HardDrive },
    { id: 'scripts', label: 'Scripts', icon: ScrollText },
    { id: 'achievements', label: 'Achievements', icon: Trophy },
    { id: 'configs', label: 'Config', icon: FileCog },
  ];

  let { selected, onselect, achievements = false, configs = false }: Props = $props();
  /** The achievements and config tabs show only when the engine can keep those rules. */
  let shown = $derived(
    TABS.filter((tab) => (tab.id !== 'achievements' || achievements) && (tab.id !== 'configs' || configs)),
  );
  let list = $state<HTMLElement>();

  function onkeydown(event: KeyboardEvent): void {
    const at = shown.findIndex((tab) => tab.id === selected);
    const to = {
      ArrowLeft: (at - 1 + shown.length) % shown.length,
      ArrowRight: (at + 1) % shown.length,
      Home: 0,
      End: shown.length - 1,
    }[event.key];
    const tab = to === undefined ? undefined : shown[to];
    if (!tab) return;
    event.preventDefault();
    onselect(tab.id);
    list?.querySelector<HTMLElement>(`#edit-tab-${tab.id}`)?.focus();
  }
</script>

<div class="tabs" role="tablist" aria-label="Edit sections" bind:this={list}>
  {#each shown as tab (tab.id)}
    <Button
      variant="ghost"
      icon={tab.icon}
      role="tab"
      id="edit-tab-{tab.id}"
      aria-selected={selected === tab.id}
      aria-controls="edit-panel"
      tabindex={selected === tab.id ? 0 : -1}
      onclick={() => onselect(tab.id)}
      {onkeydown}
    >
      {tab.label}
    </Button>
  {/each}
</div>

<style>
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
    padding-bottom: 0.5rem;
    border-bottom: 1px solid var(--border-subtle);
  }

  .tabs :global(.button[aria-selected='true']) {
    background: var(--bg-active);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }
</style>
