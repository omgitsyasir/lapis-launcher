<script lang="ts">
  import { extensions } from '../../stores/extensions.svelte';
  import Card from '../ui/Card.svelte';

  let failed = $derived(extensions.bundled?.failed ?? []);
</script>

{#if failed.length}
  <Card>
    <h2>Official extensions that did not install</h2>
    <ul>
      {#each failed as item (item.file)}
        <li><span class="mono">{item.file}</span>: {item.reason}</li>
      {/each}
    </ul>
  </Card>
{/if}

<style>
  ul {
    margin: 0.375rem 0 0;
    padding-left: 1.25rem;
    overflow-wrap: anywhere;
  }
</style>
