<script lang="ts">
  import Button from '../ui/Button.svelte';

  type Item = { label: string; reason: string; added: boolean };
  type Props = { title: string; items: Item[]; onadd: (index: number) => void };

  let { title, items, onadd }: Props = $props();
</script>

{#if items.length}
  <section>
    <h3>{title}</h3>
    <ul>
      {#each items as item, index (index)}
        <li>
          <span class="text">
            <span class="mono path">{item.label}</span>
            <span class="muted">{item.reason}</span>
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
    gap: 0.375rem;
  }

  h3 {
    font-size: 0.875rem;
  }

  li {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.375rem 0;
    border-top: 1px solid var(--border-subtle);
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
    font-size: 0.8125rem;
  }

  .path {
    overflow-wrap: anywhere;
  }
</style>
