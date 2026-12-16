<script lang="ts">
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import Button from '../ui/Button.svelte';

  type Item = { label: string; reason: string; added: boolean };
  type Props = { title: string; items: Item[]; onadd: (index: number) => void };

  let { title, items, onadd }: Props = $props();
</script>

{#if items.length}
  <section>
    <SectionHeader level={3} {title} />
    <ul>
      {#each items as item, index (index)}
        <li class="list-row">
          <span class="text">
            <span class="mono path">{item.label}</span>
            <span class="hint">{item.reason}</span>
          </span>
          <Button size="sm" disabled={item.added} onclick={() => onadd(index)}>
            {item.added ? 'Added' : 'Add'}
          </Button>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  section {
    display: grid;
    gap: var(--space-2);
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
    font-size: var(--text-sm);
  }

  .path {
    overflow-wrap: anywhere;
  }
</style>
