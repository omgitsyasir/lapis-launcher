<script lang="ts">
  import Play from 'lucide-svelte/icons/play';
  import { library } from '../../stores/library.svelte';
  import Cover from '../library/Cover.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';

  let tiles = $derived(library.games.slice(0, 2));
</script>

<p class="muted">Live preview</p>
<div class="frame" inert>
  <div class="rail">
    <strong>Lapis</strong>
    <span>Search</span>
    <span class="active">Library</span>
    <span>Installed</span>
    <span>Stats</span>
  </div>
  <div class="canvas">
    <h3>Library</h3>
    <div class="tiles">
      {#each tiles as game (game.id)}
        <Card padded={false}>
          <Cover title={game.title} cover={game.cover} header={game.header} />
        </Card>
      {:else}
        <Card padded={false}>
          <Cover title="Your game" cover={null} />
        </Card>
      {/each}
    </div>
    <Pill tone="installed">Installed</Pill>
    <span class="mono muted">42h 20m</span>
    <Button variant="primary" size="sm" icon={Play}>Play</Button>
  </div>
</div>

<style>
  .frame {
    display: flex;
    margin-top: 0.5rem;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    overflow: hidden;
    font-size: 0.6875rem;
  }

  .rail {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    flex: 0 0 5.5rem;
    min-width: 0;
    padding: 0.5rem 0.375rem;
    background: var(--bg-rail);
    border-right: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .rail > *,
  .canvas h3,
  .canvas .mono {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .active {
    padding: 0 0.25rem;
    background: var(--bg-active);
    border-radius: calc(var(--radius-base) * 0.75);
    color: var(--text-primary);
  }

  .canvas {
    display: grid;
    flex: 1;
    justify-items: start;
    gap: 0.5rem;
    min-width: 0;
    padding: 0.5rem;
    background: var(--ambient-layer) no-repeat;
  }

  .tiles {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.375rem;
    width: 100%;
  }
</style>
