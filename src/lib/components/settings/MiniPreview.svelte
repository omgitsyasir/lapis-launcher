<script lang="ts">
  import Play from 'lucide-svelte/icons/play';
  import { library } from '../../stores/library.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';

  let tiles = $derived(library.games.slice(0, 2));
</script>

<p class="muted">Live preview</p>
<div class="frame" inert>
  <div class="rail">
    <strong>Lapis</strong>
    <span class="active">All Games</span>
    <span>Installed</span>
    <span>Stats</span>
  </div>
  <div class="canvas">
    <h3>Library</h3>
    <div class="tiles">
      {#each tiles as game (game.id)}
        <Card padded={false}>
          <img src={game.cover} alt="" width="300" height="400" />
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
    padding: 0.5rem 0.375rem;
    background: var(--bg-rail);
    border-right: 1px solid var(--border-subtle);
    color: var(--text-secondary);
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
  }

  .tiles {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.375rem;
    width: 100%;
  }

  img {
    width: 100%;
    height: auto;
  }
</style>
