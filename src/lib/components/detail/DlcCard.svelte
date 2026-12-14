<script lang="ts">
  import type { DlcView } from '../../dlc-logic';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import DlcActiveControl from './DlcActiveControl.svelte';

  let { item, gameId }: { item: DlcView; gameId: string } = $props();

  // Without art or text there is nothing to fill a card with.
  let full = $derived(item.header !== null && item.description !== null);
</script>

<li class={[full ? 'full' : 'row']}>
  <Card padded={false}>
    {#if item.header}
      <img src={item.header} alt="" loading="lazy" />
    {/if}
    <div class="text">
      <p class="name">{item.name}</p>
      {#if item.releaseDate}<p class="mono muted">{item.releaseDate}</p>{/if}
      {#if item.description}<p class="muted">{item.description}</p>{/if}
      {#if item.status}
        <p class="badges">
          <Pill tone={item.status.installed ? 'installed' : 'neutral'}>
            {item.status.installed ? 'Installed' : 'Not installed'}
          </Pill>
          <Pill tone={item.status.active ? 'running' : 'neutral'}>
            {item.status.active ? 'Active' : 'Inactive'}
          </Pill>
          {#if item.status.override !== null}<span class="muted hint">Override</span>{/if}
        </p>
        <DlcActiveControl {gameId} name={item.name} status={item.status} />
      {/if}
    </div>
  </Card>
</li>

<style>
  img {
    width: 100%;
    aspect-ratio: 460 / 215;
    object-fit: cover;
  }

  .row {
    grid-column: 1 / -1;
  }

  .row img {
    max-width: 15rem;
  }

  .text {
    padding: 0.625rem 0.75rem;
  }

  .name {
    font-weight: 600;
  }

  .badges {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.375rem;
    margin-top: 0.5rem;
  }

  .hint {
    font-size: 0.75rem;
  }
</style>
