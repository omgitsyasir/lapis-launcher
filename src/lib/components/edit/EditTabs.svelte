<script lang="ts">
  import FileCog from 'lucide-svelte/icons/file-cog';
  import HardDrive from 'lucide-svelte/icons/hard-drive';
  import Image from 'lucide-svelte/icons/image';
  import Info from 'lucide-svelte/icons/info';
  import MessageSquare from 'lucide-svelte/icons/message-square';
  import Link from 'lucide-svelte/icons/link';
  import ScrollText from 'lucide-svelte/icons/scroll-text';
  import SlidersHorizontal from 'lucide-svelte/icons/sliders-horizontal';
  import Trophy from 'lucide-svelte/icons/trophy';
  import type { EditTab } from '../../edit-logic';
  import type { IconComponent } from '../../icon';
  import Button from '../ui/Button.svelte';

  type Props = { selected: EditTab; onselect: (tab: EditTab) => void; achievements?: boolean; configs?: boolean; discord?: boolean };

  const TABS: { id: EditTab; label: string; icon: IconComponent }[] = [
    { id: 'general', label: 'General', icon: Info },
    { id: 'advanced', label: 'Advanced', icon: SlidersHorizontal },
    { id: 'media', label: 'Media', icon: Image },
    { id: 'links', label: 'Links', icon: Link },
    { id: 'install', label: 'Installation & Launch', icon: HardDrive },
    { id: 'scripts', label: 'Scripts', icon: ScrollText },
    { id: 'achievements', label: 'Achievements', icon: Trophy },
    { id: 'configs', label: 'Config', icon: FileCog },
    { id: 'discord', label: 'Discord', icon: MessageSquare },
  ];

  let { selected, onselect, achievements = false, configs = false, discord = false }: Props = $props();
  /** The achievements and config tabs show only when the engine can keep those rules; Discord only when its extension is on. */
  let shown = $derived(
    TABS.filter((tab) => (tab.id !== 'achievements' || achievements) && (tab.id !== 'configs' || configs)
      && (tab.id !== 'discord' || discord)),
  );
  let list = $state<HTMLElement>();

  // The bar scrolls sideways rather than wrapping; keep the chosen tab in view.
  $effect(() => {
    list
      ?.querySelector<HTMLElement>(`#edit-tab-${selected}`)
      ?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  });

  // Which ends have tabs scrolled out of sight; those ends fade instead of showing a scrollbar.
  let before = $state(false);
  let after = $state(false);

  function measure(): void {
    if (!list) return;
    before = list.scrollLeft > 2;
    after = list.scrollLeft + list.clientWidth < list.scrollWidth - 2;
  }

  $effect(() => {
    if (!list) return;
    const bar = list;
    const observer = new ResizeObserver(measure);
    observer.observe(bar);
    // Svelte adds wheel handlers as passive; this one has to stop the page scrolling.
    bar.addEventListener('wheel', onwheel, { passive: false });
    measure();
    return () => {
      observer.disconnect();
      bar.removeEventListener('wheel', onwheel);
    };
  });

  /** A plain mouse wheel scrolls the bar sideways while it overflows. */
  function onwheel(event: WheelEvent): void {
    if (!list || (!before && !after) || Math.abs(event.deltaX) >= Math.abs(event.deltaY)) return;
    event.preventDefault();
    list.scrollLeft += event.deltaY;
  }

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

<div class="bar">
<div
  class="tabs"
  class:before
  class:after
  role="tablist"
  aria-label="Edit sections"
  bind:this={list}
  onscroll={measure}
>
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
</div>

<style>
  .bar {
    border-bottom: 1px solid var(--border-subtle);
  }

  /* Scrolls sideways with no scrollbar; an end with tabs out of sight fades out. A mask
     reads only alpha, so the opaque stops can be any token. */
  .tabs {
    --fade: 3rem;
    --edge-start: var(--text-primary);
    --edge-end: var(--text-primary);
    display: flex;
    flex-wrap: nowrap;
    gap: 0.25rem;
    padding-bottom: 0.5rem;
    overflow-x: auto;
    overscroll-behavior-x: contain;
    scrollbar-width: none;
    mask-image: linear-gradient(
      to right,
      var(--edge-start),
      var(--text-primary) var(--fade),
      var(--text-primary) calc(100% - var(--fade)),
      var(--edge-end)
    );
  }

  .tabs::-webkit-scrollbar {
    display: none;
  }

  .tabs.before {
    --edge-start: transparent;
  }

  .tabs.after {
    --edge-end: transparent;
  }

  .tabs :global(.button) {
    flex-shrink: 0;
    white-space: nowrap;
  }

  .tabs :global(.button[aria-selected='true']) {
    background: var(--bg-active);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }
</style>
