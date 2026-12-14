<script lang="ts">
  import { PLACEHOLDER_HELP } from '../../processor-logic';
</script>

<dl class="help">
  {#each PLACEHOLDER_HELP as item (item.token)}
    <dt class="mono">{item.token}</dt>
    <dd class="muted">{item.meaning}</dd>
  {/each}
  <dt class="mono">{'{{ }}'}</dt>
  <dd class="muted">a literal brace</dd>
</dl>

<style>
  .help {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.125rem 0.75rem;
    font-size: 0.8125rem;
  }
</style>
