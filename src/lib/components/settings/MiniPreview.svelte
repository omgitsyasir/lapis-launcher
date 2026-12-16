<script lang="ts">
  import Play from 'lucide-svelte/icons/play';
  import { library } from '../../stores/library.svelte';
  import Cover from '../library/Cover.svelte';
  import Card from '../ui/Card.svelte';
  import Button from '../ui/Button.svelte';

  let hero = $derived(library.games[0]);
  let tiles = $derived(library.games.slice(0, 4));
</script>

<p class="label">Preview</p>
<div class="frame" inert>
  <div class="rail">
    <strong>Lapis</strong>
    <span class="active">Library</span>
    <span>Recent</span>
    <span>Installed</span>
    <span>Stats</span>
  </div>
  <div class="canvas">
    <div class="banner">
      <Cover title={hero?.title ?? 'Your game'} cover={hero?.header ?? hero?.cover ?? null} />
      <Button class="play" variant="primary" size="sm" icon={Play}>Play</Button>
    </div>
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
  </div>
</div>
<p class="hint">Changes show here as you make them.</p>

<style>
  .label {
    margin: 0;
    font-size: var(--text-label);
    font-weight: 650;
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .frame {
    display: flex;
    min-height: 15.5rem;
    margin: var(--space-2) 0;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 1.4);
    overflow: hidden;
    font-size: 0.75rem;
  }

  .rail {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    flex: 0 0 5.75rem;
    min-width: 0;
    padding: 0.75rem 0.5rem;
    background: var(--bg-rail);
    border-right: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .rail > * {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .rail strong {
    margin-bottom: 0.375rem;
    color: var(--text-primary);
  }

  .active {
    padding: 0.125rem 0.375rem;
    background: var(--bg-active);
    border-radius: calc(var(--radius-base) * 0.75);
    color: var(--text-primary);
  }

  .canvas {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 0.625rem;
    min-width: 0;
    padding: 0.75rem;
    background:
      var(--art-layer) no-repeat,
      var(--ambient-layer) no-repeat;
  }

  .banner {
    position: relative;
    height: 6rem;
    overflow: hidden;
    border-radius: var(--radius-base);
  }

  .banner :global(.art) {
    aspect-ratio: auto;
    height: 100%;
    object-fit: cover;
  }

  .banner :global(.play) {
    position: absolute;
    left: 0.5rem;
    bottom: 0.5rem;
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 0.375rem;
  }
</style>
