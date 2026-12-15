<script lang="ts">
  import Download from 'lucide-svelte/icons/download';
  import Play from 'lucide-svelte/icons/play';
  import Square from 'lucide-svelte/icons/square';
  import Wrench from 'lucide-svelte/icons/wrench';
  import { isPreviewData } from '../../api';
  import { formatBytes, formatDate, formatPlaytime, reviewLabel } from '../../format';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import { friendly } from '../../play-errors';
  import { primaryAction } from '../../setup-logic';
  import { statusOf } from '../../status';
  import { library, type Pending } from '../../stores/library.svelte';
  import { providers } from '../../stores/providers.svelte';
  import { saves } from '../../stores/saves.svelte';
  import { setupFlow } from '../../stores/setup-flow.svelte';
  import { transfers } from '../../stores/transfers.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import AcquireDialog from './AcquireDialog.svelte';
  import RunControls from './RunControls.svelte';
  import SendToFriend from './SendToFriend.svelte';
  import GameSettingsMenu from './GameSettingsMenu.svelte';
  import RefreshStatus from './RefreshStatus.svelte';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();

  const BUSY: Record<Pending, string> = {
    launching: 'Starting…',
    stopping: 'Stopping…',
    suspending: 'Suspending…',
    resuming: 'Resuming…',
    backingUp: 'Taking snapshot…',
    restoring: 'Restoring…',
    uninstalling: 'Uninstalling…',
  };

  let pending = $derived(library.pending.get(game.id));
  let feedback = $derived(library.feedback.get(game.id));
  let resumable = $derived(transfers.resumableFor(game.id));
  let status = $derived(statusOf(game));
  // Live, the engine launches only its own actions; sidecar names would be refused.
  let profiles = $derived(
    isPreviewData
      ? (details?.launchProfiles ?? [])
      : game.actions.map((name) => ({ name, requiresDlc: false })),
  );
  let chosen = $state<string | null>(null);
  let acquire = $state<AcquireDialog>();
  let notInstalled = $derived(game.state === 'Catalog' || game.state === 'Available');
  let review = $derived(details?.review ?? null);
  let reviewText = $derived(review ? reviewLabel(review.score) : null);

  // The primary profile is left unnamed: the engine knows which action that is.
  function play(): Promise<void> {
    const profile = profiles.find((item) => item.name === chosen && !item.requiresDlc);
    return library.launch(game.id, profile === profiles[0] ? undefined : profile?.name);
  }

  let isRunning = $derived(game.state === 'Running' || game.state === 'Suspended');

  let action = $derived.by(() => {
    const kind = primaryAction({ setup: game.setup, canPlay: game.canPlay, running: isRunning, resumable: !!resumable });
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
          label: 'Not installed', icon: Download, run: null,
          hint: 'Games appear as playable once something installs them.',
        };
    }
  });
</script>

<div class="bar">
  <Button
    variant="primary"
    icon={action.icon}
    disabled={pending !== undefined || action.run === null}
    onclick={() => void action.run?.()}
  >
    {pending ? BUSY[pending] : action.label}
  </Button>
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
  {#if notInstalled && providers.acquisition.length}
    <Button icon={Download} onclick={() => acquire?.show()}>Acquire…</Button>
  {/if}
  <GameSettingsMenu {game} />
  <RunControls {game} />
  <SendToFriend {game} />
  <Pill tone={status.tone}>{status.label}</Pill>
  {#if game.overlays.length}
    <Pill tone="accent">Emulator on</Pill>
  {/if}
  {#if saves.conflictGames.has(game.id)}
    <Pill tone="warn">Save conflict</Pill>
  {/if}
  {#if review && reviewText}
    <Pill tone={review.score >= 6 ? 'installed' : review.score === 5 ? 'warn' : 'error'}>
      {reviewText}{review.percent === null ? '' : ` · ${review.percent}%`}
    </Pill>
  {/if}
  {#if details?.metacritic}
    <Pill>Metacritic {details.metacritic}</Pill>
  {/if}
  <dl>
    <div>
      <dt class="muted">Played</dt>
      <dd class="mono">{formatPlaytime(game.playtimeMinutes)}</dd>
    </div>
    <div>
      <dt class="muted">Last played</dt>
      <dd class="mono">{game.lastPlayed ? formatDate(game.lastPlayed) : 'Never'}</dd>
    </div>
    <div>
      <dt class="muted">Size</dt>
      <dd class="mono">{game.sizeBytes === null ? 'Unknown' : formatBytes(game.sizeBytes)}</dd>
    </div>
  </dl>
</div>
<AcquireDialog bind:this={acquire} {game} />
<RefreshStatus {game} />
{#if game.stateDetail}
  <p>{game.stateDetail}</p>
{/if}
{#if notInstalled && !providers.acquisition.length}
  <p class="muted">Enable an acquisition extension in Extensions to download this game.</p>
{/if}
{#if action.hint}
  <p class="muted">{action.hint}</p>
{/if}
{#if feedback?.error}
  <p role="alert">{friendly(feedback.error)} <span class="mono muted">{feedback.error.code}</span></p>
{/if}
{#each feedback?.notices ?? [] as notice}
  <p class="muted" role="status">{notice}</p>
{/each}

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem;
    padding: 0.875rem 0;
  }

  select {
    max-width: 16rem;
  }

  dl {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem 1.25rem;
    margin-left: auto;
    font-size: 0.8125rem;
  }
</style>
