<script lang="ts">
  import { updates } from '../../stores/updates.svelte';
  import BrandIcon from '../patterns/BrandIcon.svelte';
  import { GROUP_LABELS, type SettingsSectionDef } from './settings-sections';

  type Props = {
    /** The sections to list, already filtered by the search. */
    sections: SettingsSectionDef[];
    current: string;
    query: string;
    searchInput?: HTMLInputElement;
    onselect: (id: string) => void;
  };

  let { sections, current, query = $bindable(), searchInput = $bindable(), onselect }: Props = $props();

  $effect(() => {
    void updates.load();
  });

  let groups = $derived(
    GROUP_LABELS.map((group) => ({ ...group, items: sections.filter((s) => s.group === group.id) }))
      .filter((group) => group.items.length > 0),
  );
</script>

<nav aria-label="Settings sections">
  <h1>Settings</h1>
  <div class="search">
    <input
      bind:this={searchInput}
      bind:value={query}
      type="text"
      placeholder="Search settings"
      aria-label="Search settings"
    />
    <kbd aria-hidden="true">/</kbd>
  </div>
  {#each groups as group (group.id)}
    <div class="group" role="group" aria-label={group.label || 'More'}>
      {#if group.label}<p class="group-label" aria-hidden="true">{group.label}</p>{/if}
      {#each group.items as section (section.id)}
        {@const Icon = section.icon}
        <button
          type="button"
          class="item"
          aria-current={current === section.id ? 'page' : undefined}
          onclick={() => onselect(section.id)}
        >
          {#if section.brand}
            <BrandIcon brand={section.brand} size="1rem" />
          {:else}
            <Icon size="1rem" strokeWidth={1.5} aria-hidden="true" />
          {/if}
          <span>{section.label}</span>
        </button>
      {/each}
    </div>
  {:else}
    <p class="muted">No matching settings.</p>
  {/each}
  <p class="version hint">{updates.info?.version ? `Lapis Launcher ${updates.info.version}` : 'Lapis Launcher'}</p>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    overflow-x: hidden;
    overflow-y: auto;
    padding: var(--space-4) var(--space-3);
    background: var(--bg-surface);
    border-right: 1px solid var(--border-subtle);
  }

  h1 {
    margin: 0 0 var(--space-3) var(--space-2);
    font-size: 1.25rem;
  }

  .search {
    position: relative;
    margin-bottom: var(--space-3);
  }

  .search input {
    width: 100%;
    padding-right: 2rem;
  }

  kbd {
    position: absolute;
    top: 50%;
    right: var(--space-2);
    transform: translateY(-50%);
    padding: 0 0.375rem;
    border: 1px solid var(--border-subtle);
    border-radius: 0.25rem;
    font-family: inherit;
    font-size: var(--text-xs);
    color: var(--text-muted);
    pointer-events: none;
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    margin-bottom: var(--space-3);
  }

  .group-label {
    margin: var(--space-1) 0 var(--space-1) var(--space-2);
    font-size: var(--text-label);
    font-weight: 650;
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .item {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: calc(var(--radius-base) * 0.75);
    background: transparent;
    color: var(--text-secondary);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .item:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .item[aria-current='page'] {
    background: var(--bg-active);
    color: var(--text-primary);
  }

  .version {
    margin: auto 0 0 var(--space-2);
    padding-top: var(--space-3);
  }
</style>
