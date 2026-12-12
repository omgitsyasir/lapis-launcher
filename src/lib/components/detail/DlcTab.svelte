<script lang="ts">
  import type { GameDetails } from '../../media-types';
  import Card from '../ui/Card.svelte';

  let { details }: { details: GameDetails } = $props();
</script>

<ul>
  {#each details.dlc as item (item.appId)}
    <!-- Without art or text there is nothing to fill a card with. -->
    {@const full = item.header !== null && item.description !== null}
    <li class={[full ? 'full' : 'row']}>
      <Card padded={false}>
        {#if item.header}
          <img src={item.header} alt="" loading="lazy" />
        {/if}
        <div class="text">
          <p class="name">{item.name}</p>
          {#if item.releaseDate}<p class="mono muted">{item.releaseDate}</p>{/if}
          {#if item.description}<p class="muted">{item.description}</p>{/if}
        </div>
      </Card>
    </li>
  {/each}
</ul>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: 0.75rem;
  }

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
</style>
