<script lang="ts">
  import Download from 'lucide-svelte/icons/download';
  import FolderOpen from 'lucide-svelte/icons/folder-open';
  import Play from 'lucide-svelte/icons/play';
  import Square from 'lucide-svelte/icons/square';
  import Wrench from 'lucide-svelte/icons/wrench';
  import { isPreviewData } from '../../api';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import { primaryAction } from '../../setup-logic';
  import { discord } from '../../stores/discord.svelte';
  import { library, type Pending } from '../../stores/library.svelte';
  import { providers } from '../../stores/providers.svelte';
  import { setupFlow } from '../../stores/setup-flow.svelte';
  import { transfers } from '../../stores/transfers.svelte';
  import Button from '../ui/Button.svelte';
  import PlayMenu from './PlayMenu.svelte';

  type Props = { game: GameView; details: GameDetails | null; onacquire: () => void };

  let { game, details, onacquire }: Props = $props();

  const BUSY: Record<Pending, string> = {
    launching: 'Launching…',
    stopping: 'Stopping…',
    suspending: 'Suspending…',
    resuming: 'Resuming…',
    backingUp: 'Taking snapshot…',
    restoring: 'Restoring…',
    uninstalling: 'Uninstalling…',
  };

  let pending = $derived(library.pending.get(game.id));
  let resumable = $derived(transfers.resumableFor(game.id));
  // Live, the engine launches only its own actions; sidecar names would be refused.
  let profiles = $derived(
    isPreviewData
      ? (details?.launchProfiles ?? [])
      : game.actions.map((name) => ({ name, requiresDlc: false })),
  );
  let chosen = $state<string | null>(null);
  let isRunning = $derived(game.state === 'Running' || game.state === 'Suspended');
  let canAcquire = $derived(providers.acquisition.length > 0);

  // The primary profile is left unnamed: the engine knows which action that is.
  function profileName(): string | undefined {
    const profile = profiles.find((item) => item.name === chosen && !item.requiresDlc);
    return profile === profiles[0] ? undefined : profile?.name;
  }

  const play = (): Promise<void> => library.launch(game.id, profileName());
  const playPrivately = (): Promise<void> => library.launch(game.id, profileName(), { private: 'true' });

  let kind = $derived(
    primaryAction({ setup: game.setup, canPlay: game.canPlay, running: isRunning, resumable: !!resumable }),
  );

  let action = $derived.by(() => {
    switch (kind) {
      case 'stop':
        return { label: 'Stop', icon: Square, run: () => library.stop(game.id), hint: '' };
      case 'play':
        return { label: 'Play', icon: Play, run: play, hint: '' };
      case 'setup':
        return {
          label: 'Set up…', icon: Wrench, run: () => setupFlow.open(game.id, 'setup'),
          hint: game.state === 'Installed'
            ? 'This game has nothing to launch yet. Choose its program to set it up.'
            : '',
        };
      case 'resume': {
        const job = resumable;
        return { label: 'Resume', icon: Download, run: job ? () => transfers.resume(job) : null, hint: '' };
      }
      case 'unavailable':
        return {
          label: 'Unavailable', icon: Download, run: null,
          hint: 'This game cannot be played on this device.',
        };
      default:
        return {
          label: 'Install', icon: Download, run: canAcquire ? onacquire : null,
          hint: canAcquire ? '' : 'Enable an acquisition extension in Extensions to download this game.',
        };
    }
  });
</script>

<div class="main">
  <div class="row">
    <Button
      variant="primary"
      icon={action.icon}
      class={['main-button', pending === 'launching' && 'launching']}
      disabled={pending !== undefined || action.run === null}
      onclick={() => void action.run?.()}
    >
      {pending ? BUSY[pending] : action.label}
    </Button>
    {#if kind === 'notInstalled'}
      <Button icon={FolderOpen} onclick={() => void setupFlow.open(game.id, 'setup')}>Add from disk</Button>
    {/if}
    {#if kind === 'play' && discord.available && pending === undefined}
      <PlayMenu onprivate={() => void playPrivately()} />
    {/if}
    {#if profiles.length > 1}
      <select
        aria-label="Launch profile"
        disabled={pending !== undefined || isRunning}
        value={chosen ?? profiles[0]?.name}
        onchange={(event) => (chosen = event.currentTarget.value)}
      >
        {#each profiles as profile (profile.name)}
          <option value={profile.name} disabled={profile.requiresDlc}>
            {profile.name}{profile.requiresDlc ? ' (Requires DLC)' : ''}
          </option>
        {/each}
      </select>
    {/if}
  </div>
  {#if action.hint}
    <p class="hint">{action.hint}</p>
  {/if}
</div>

<style>
  .main {
    display: grid;
    gap: var(--space-1);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  select {
    max-width: 16rem;
  }

  .main :global(.main-button) {
    position: relative;
    overflow: hidden;
    min-height: 2.75rem;
    padding: 0 var(--space-5);
    font-size: 0.9375rem;
    font-weight: 700;
    transition:
      background-color var(--motion-fast) var(--ease-standard),
      transform var(--motion-fast) var(--ease-out);
  }

  .main :global(.main-button:active:enabled) {
    transform: scale(0.97);
  }

  /* The sweep is a pseudo-element moved with transform; it runs only while launching. */
  .main :global(.main-button.launching::after) {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(
      to right,
      transparent,
      color-mix(in oklab, var(--accent-fg) 35%, transparent),
      transparent
    );
    pointer-events: none;
    animation: sweep var(--motion-spin) var(--ease-standard) infinite;
  }

  @keyframes sweep {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(100%);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .main :global(.main-button) {
      transition: none;
    }

    .main :global(.main-button:active:enabled) {
      transform: none;
    }

    .main :global(.main-button.launching::after) {
      animation: none;
    }
  }
</style>
