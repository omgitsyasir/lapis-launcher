<script lang="ts">
  import { formatBytes, formatDate } from '../../format';
  import { library } from '../../stores/library.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
</script>

<ul>
  {#each library.saves as save (save.id)}
    <Card as="li">
      <h3>{save.title}</h3>
      <p>{save.label}</p>
      <p class="mono muted">{formatDate(save.createdAt)} · {formatBytes(save.sizeBytes)}</p>
      {#if save.conflict}
        <Pill tone="warn">Conflict</Pill>
      {/if}
    </Card>
  {:else}
    <li class="muted">No snapshots yet.</li>
  {/each}
</ul>

<style>
  ul {
    display: grid;
    gap: 0.5rem;
  }

  .mono {
    font-size: 0.75rem;
  }
</style>
