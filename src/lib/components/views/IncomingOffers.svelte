<script lang="ts">
  import { p2pOffers } from '../../stores/p2p-offers.svelte';
  import Card from '../ui/Card.svelte';
  import IncomingOfferRow from './IncomingOfferRow.svelte';
</script>

<Card>
  <h2>Offers for you</h2>
  {#if p2pOffers.incoming.length === 0}
    <p class="muted">Nothing offered right now. Nothing is accepted or installed without your click.</p>
  {:else}
    <ul>
      {#each p2pOffers.incoming as offer (offer.offerId)}
        <IncomingOfferRow {offer} />
      {/each}
    </ul>
  {/if}
</Card>

<style>
  ul {
    display: grid;
    gap: 0.625rem;
    margin-top: 0.5rem;
  }

  p {
    margin: 0.375rem 0;
  }
</style>
