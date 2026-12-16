<script lang="ts">
  import type { SideView } from '../../conflict-logic';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';

  let { view }: { view: SideView } = $props();
</script>

<Card class="side">
  <header>
    <h3>{view.title}</h3>
    {#if view.newer}<Pill tone="accent">Newer</Pill>{/if}
  </header>
  <dl>
    <div>
      <dt>Saved</dt>
      <dd title={view.absolute}>{view.relative}</dd>
    </div>
    <div>
      <dt>Playtime</dt>
      <dd class="mono">{view.playtime ?? 'Unknown'}</dd>
    </div>
    <div>
      <dt>Size</dt>
      <dd class="mono">{view.size}</dd>
    </div>
  </dl>
</Card>

<style>
  :global(.side) {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-4);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  h3 {
    margin: 0;
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  dl {
    display: grid;
    gap: var(--space-2);
    margin: 0;
  }

  dl div {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
    font-size: var(--text-sm);
  }

  dt {
    color: var(--text-muted);
  }

  dd {
    margin: 0;
    text-align: right;
  }
</style>
