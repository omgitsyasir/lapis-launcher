<script lang="ts">
  import Download from 'lucide-svelte/icons/download';
  import Play from 'lucide-svelte/icons/play';
  import Square from 'lucide-svelte/icons/square';
  import { formatBytes, formatDate, formatPlaytime } from '../../format';
  import { GAME_STATUS } from '../../status';
  import { library, type Pending } from '../../stores/library.svelte';
  import { saves } from '../../stores/saves.svelte';
  import { transfers } from '../../stores/transfers.svelte';
  import Cover from '../library/Cover.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import SavePanel from './SavePanel.svelte';

  let { id }: { id: string } = $props();

  const BUSY: Record<Pending, string> = {
    launching: 'Starting…',
    stopping: 'Stopping…',
    backingUp: 'Backing up…',
    restoring: 'Restoring…',
  };

  let game = $derived(library.find(id));
  let pending = $derived(library.pending.get(id));
  let feedback = $derived(library.feedback.get(id));
  let resumable = $derived(transfers.resumableFor(id));

  let action = $derived.by(() => {
    if (!game) return null;
    if (game.state === 'Running') {
      return { label: 'Stop', icon: Square, run: () => library.stop(id), hint: '' };
    }
    if (game.canPlay) {
      return { label: 'Play', icon: Play, run: () => library.launch(id), hint: '' };
    }
    if (resumable) {
      const job = resumable;
      return { label: 'Resume', icon: Download, run: () => transfers.resume(job), hint: '' };
    }
    const installed = game.state === 'Installed';
    return {
      label: installed ? 'Unavailable' : 'Not installed',
      icon: Download,
      run: null,
      hint: installed
        ? 'This game cannot be played on this device.'
        : 'Games appear as playable once something installs them.',
    };
  });

  // Keyboard users land on the title instead of losing focus with the grid.
  const focusOnMount = (node: HTMLElement) => node.focus({ preventScroll: true });
</script>

{#if game && action}
  {@const status = GAME_STATUS[game.state]}
  <article>
    <header class="hero">
      {#if game.cover}
        <img class="tint" src={game.cover} alt="" />
      {/if}
      <div class="cover">
        <Cover title={game.title} cover={game.cover} />
      </div>
      <div class="heading">
        <h1 tabindex="-1" {@attach focusOnMount}>{game.title}</h1>
        <p class="muted">{[game.developer, game.genre].filter(Boolean).join(' · ')}</p>
        <div class="pills">
          <Pill tone={status.tone}>{status.label}</Pill>
          {#if saves.conflictGames.has(id)}
            <Pill tone="warn">Save conflict</Pill>
          {/if}
        </div>
        {#if game.stateDetail}
          <p>{game.stateDetail}</p>
        {/if}
        <p class="mono">{formatPlaytime(game.playtimeMinutes)} played</p>
        <Button
          variant="primary"
          icon={action.icon}
          disabled={pending !== undefined || action.run === null}
          onclick={() => void action.run?.()}
        >
          {pending ? BUSY[pending] : action.label}
        </Button>
        {#if action.hint}
          <p class="muted">{action.hint}</p>
        {/if}
        {#if feedback?.error}
          <p role="alert">{feedback.error.message} <span class="mono muted">{feedback.error.code}</span></p>
        {/if}
        {#each feedback?.notices ?? [] as notice}
          <p class="muted" role="status">{notice}</p>
        {/each}
      </div>
    </header>
    <Card>
      <h2>About</h2>
      <p>{game.description || 'No description.'}</p>
      <dl>
        <dt class="muted">Size</dt>
        <dd class="mono">{game.sizeBytes === null ? 'Unknown' : formatBytes(game.sizeBytes)}</dd>
        <dt class="muted">Last played</dt>
        <dd class="mono">{game.lastPlayed ? formatDate(game.lastPlayed) : 'Never'}</dd>
      </dl>
    </Card>
    <SavePanel {game} />
  </article>
{:else}
  <p class="muted">That game is no longer in the library.</p>
{/if}

<style>
  .hero {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 1.25rem;
    margin: -1.25rem -1.25rem 1.25rem;
    padding: 2.5rem 1.25rem 1.25rem;
    overflow: hidden;
    isolation: isolate;
  }

  .tint {
    position: absolute;
    inset: 0;
    z-index: -2;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: blur(48px) saturate(1.2);
    transform: scale(1.3);
    opacity: 0.6;
  }

  .hero::after {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: linear-gradient(to bottom, var(--scrim), var(--bg-canvas));
  }

  .cover {
    width: 10rem;
    overflow: hidden;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  .heading {
    display: grid;
    flex: 1 1 12rem;
    justify-items: start;
    gap: 0.5rem;
  }

  .pills {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
  }

  h2 {
    margin-bottom: 0.5rem;
  }

  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.25rem 1rem;
    margin-top: 1rem;
  }

  article > :global(.card + .card) {
    margin-top: 0.75rem;
  }
</style>
