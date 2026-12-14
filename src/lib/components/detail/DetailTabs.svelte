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
    tabs: { id: TabId; label: string }[];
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
    </Button>
  {/each}
</div>

<style>
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
    margin-bottom: 0.75rem;
    padding-bottom: 0.5rem;
    border-bottom: 1px solid var(--border-subtle);
  }

  .tabs :global(.button[aria-selected='true']) {
    background: var(--bg-active);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }
</style>
