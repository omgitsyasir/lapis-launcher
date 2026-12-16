<script lang="ts">
  import { friendly } from '../../play-errors';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import { library } from '../../stores/library.svelte';
  import Notice from '../patterns/Notice.svelte';
  import AcquireDialog from './AcquireDialog.svelte';
  import GameSettingsMenu from './GameSettingsMenu.svelte';
  import HeaderStats from './HeaderStats.svelte';
  import MainAction from './MainAction.svelte';
  import RefreshStatus from './RefreshStatus.svelte';
  import RunControls from './RunControls.svelte';
  import SendToFriend from './SendToFriend.svelte';
  import StatusChips from './StatusChips.svelte';

  type Props = { game: GameView; details: GameDetails | null; onresolve: () => void };

  let { game, details, onresolve }: Props = $props();

  let feedback = $derived(library.feedback.get(game.id));
  let acquire = $state<AcquireDialog>();
</script>

<div class="bar">
  <MainAction {game} {details} onacquire={() => acquire?.show()} />
  <GameSettingsMenu {game} />
  <RunControls {game} />
  <SendToFriend {game} />
  <HeaderStats {game} />
</div>
<div class="status">
  <StatusChips {game} {details} {onresolve} />
</div>
<AcquireDialog bind:this={acquire} {game} />
<RefreshStatus {game} />
{#if game.stateDetail}
  <p>{game.stateDetail}</p>
{/if}
{#if feedback?.error}
  <Notice tone="error" error={{ message: friendly(feedback.error), code: feedback.error.code }} />
{/if}
{#each feedback?.notices ?? [] as notice}
  <Notice tone="info">{notice}</Notice>
{/each}

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-5) 0 var(--space-3);
  }

  .status {
    padding-bottom: var(--space-2);
  }
</style>
