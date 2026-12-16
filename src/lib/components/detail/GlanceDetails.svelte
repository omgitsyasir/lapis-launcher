<script lang="ts">
  import Globe from 'lucide-svelte/icons/globe';
  import ScrollText from 'lucide-svelte/icons/scroll-text';
  import Store from 'lucide-svelte/icons/store';
  import type { GameLink, GlanceRow } from '../../glance-logic';
  import { splitTags } from '../../glance-logic';
  import type { IconComponent } from '../../icon';
  import Skeleton from '../patterns/Skeleton.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';

  type Props = { rows: GlanceRow[]; tags: string[]; links: GameLink[]; loading: boolean };

  let { rows, tags, links, loading }: Props = $props();

  const ICONS: Record<GameLink['key'], IconComponent> = { store: Store, website: Globe, wiki: ScrollText };

  let expanded = $state(false);
  let split = $derived(splitTags(tags));
  let listed = $derived(expanded ? tags : split.shown);
</script>

{#if loading && !rows.length}
  <div class="loading" aria-hidden="true">
    <Skeleton text />
    <Skeleton text width="70%" />
    <Skeleton text width="50%" />
  </div>
{/if}
{#if rows.length}
  <dl>
    {#each rows as row (row.label)}
      <dt class="muted">{row.label}</dt>
      <dd>{row.value}</dd>
    {/each}
  </dl>
{/if}
{#if tags.length}
  <ul class="tags" aria-label="Tags">
    {#each listed as tag (tag.toLocaleLowerCase())}
      <li><Pill>{tag}</Pill></li>
    {/each}
    {#if split.rest.length}
      <li>
        <button
          type="button"
          class="more"
          aria-expanded={expanded}
          aria-label={expanded ? 'Show fewer tags' : `Show ${split.rest.length} more tags`}
          onclick={() => (expanded = !expanded)}
        >
          <Pill>{expanded ? 'Show fewer' : `+${split.rest.length}`}</Pill>
        </button>
      </li>
    {/if}
  </ul>
{/if}
{#if links.length}
  <div class="links">
    {#each links as link (link.key)}
      <Button size="sm" icon={ICONS[link.key]} onclick={() => window.open(link.url, '_blank', 'noopener,noreferrer')}>
        {link.label}
      </Button>
    {/each}
  </div>
{/if}

<style>
  .loading {
    display: grid;
    gap: var(--space-2);
  }

  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-2) var(--space-4);
    font-size: var(--text-sm);
  }

  dd {
    overflow-wrap: anywhere;
  }

  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .more {
    cursor: pointer;
  }

  .links {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
