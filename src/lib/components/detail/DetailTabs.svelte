<script lang="ts" module>
  export type TabId = 'overview' | 'achievements' | 'media' | 'dlc' | 'versions' | 'saves';
</script>

<script lang="ts">
  import FileText from 'lucide-svelte/icons/file-text';
  import GitBranch from 'lucide-svelte/icons/git-branch';
  import Images from 'lucide-svelte/icons/images';
  import PackagePlus from 'lucide-svelte/icons/package-plus';
  import Save from 'lucide-svelte/icons/save';
  import Trophy from 'lucide-svelte/icons/trophy';
  import type { IconComponent } from '../../icon';
  import Button from '../ui/Button.svelte';

  type Props = {
    tabs: { id: TabId; label: string; count?: string }[];
    selected: TabId;
    onselect: (id: TabId) => void;
  };

  const ICONS: Record<TabId, IconComponent> = {
    overview: FileText,
    achievements: Trophy,
    media: Images,
    dlc: PackagePlus,
    versions: GitBranch,
    saves: Save,
  };

  let { tabs, selected, onselect }: Props = $props();
  let list = $state<HTMLElement>();
  // The underline is one element, moved with transform to the selected tab.
  let mark = $state({ x: 0, w: 0 });
  let ready = $state(false);

  // Sub-pixel boxes, relative to the list's content (its scroll included), so the bar covers the
  // whole tab: icon, label and count.
  function measure(): void {
    const tab = list?.querySelector<HTMLElement>(`#detail-tab-${selected}`);
    if (!list || !tab) return;
    const box = tab.getBoundingClientRect();
    const from = list.getBoundingClientRect();
    mark = { x: box.left - from.left + list.scrollLeft - list.clientLeft, w: box.width };
  }

  // Re-measures when the selection or the tab set changes, and when the list is resized.
  $effect(() => {
    void [selected, tabs];
    measure();
    // Enable the slide only after the first position is in place.
    const frame = requestAnimationFrame(() => (ready = true));
    return () => cancelAnimationFrame(frame);
  });

  // A tab's own width can change without the list changing (a web font or a count arriving), so
  // every tab is watched too; fonts that finish loading re-measure once more.
  $effect(() => {
    void tabs;
    if (!list) return;
    const observer = new ResizeObserver(measure);
    observer.observe(list);
    for (const tab of list.querySelectorAll<HTMLElement>('[role="tab"]')) observer.observe(tab);
    let live = true;
    void document.fonts?.ready.then(() => live && measure());
    return () => {
      live = false;
      observer.disconnect();
    };
  });

  function onkeydown(event: KeyboardEvent): void {
    const at = tabs.findIndex((tab) => tab.id === selected);
    const to = {
      ArrowLeft: (at - 1 + tabs.length) % tabs.length,
      ArrowRight: (at + 1) % tabs.length,
      Home: 0,
      End: tabs.length - 1,
    }[event.key];
    const tab = to === undefined ? undefined : tabs[to];
    if (!tab) return;
    event.preventDefault();
    onselect(tab.id);
    list?.querySelector<HTMLElement>(`#detail-tab-${tab.id}`)?.focus();
  }
</script>

<div class="tabs" role="tablist" aria-label="Game sections" bind:this={list}>
  {#each tabs as tab (tab.id)}
    <Button
      variant="ghost"
      icon={ICONS[tab.id]}
      role="tab"
      id="detail-tab-{tab.id}"
      aria-selected={selected === tab.id}
      aria-controls="detail-panel"
      tabindex={selected === tab.id ? 0 : -1}
      onclick={() => onselect(tab.id)}
      {onkeydown}
    >
      {tab.label}
      {#if tab.count}<span class="count mono">{tab.count}</span>{/if}
    </Button>
  {/each}
  <span
    class={['indicator', ready && 'ready']}
    style="transform: translateX({mark.x}px) scaleX({mark.w})"
    aria-hidden="true"
  ></span>
</div>

<style>
  .tabs {
    position: relative;
    display: flex;
    gap: var(--space-1);
    margin: var(--space-4) 0 var(--space-4);
    overflow-x: auto;
    /* Room inside the scroller so focus rings are not clipped. */
    padding: var(--space-1);
    /* The divider is drawn inside the scroller (a border would sit outside it, where the bar is
     * clipped), so the bar at bottom 0 lies exactly on it. */
    box-shadow: inset 0 -1px 0 var(--border-subtle);
    /* No scrollbar between the tabs and the divider; the tabs still scroll and take arrow keys. */
    scrollbar-width: none;
  }

  .tabs::-webkit-scrollbar {
    display: none;
  }

  .tabs :global(.button) {
    border-radius: var(--radius-base) var(--radius-base) 0 0;
    min-height: 2.5rem;
    color: var(--text-muted);
    font-weight: 550;
  }

  .tabs :global(.button:hover:enabled) {
    color: var(--text-primary);
  }

  .tabs :global(.button[aria-selected='true']) {
    background: transparent;
    color: var(--text-primary);
  }

  .count {
    color: var(--text-muted);
    font-size: var(--text-xs);
  }

  .indicator {
    position: absolute;
    bottom: 0;
    left: 0;
    width: 1px;
    height: 2px;
    background: var(--accent);
    transform-origin: left;
    pointer-events: none;
  }

  .indicator.ready {
    transition: transform var(--motion-base) var(--ease-out);
  }
</style>
