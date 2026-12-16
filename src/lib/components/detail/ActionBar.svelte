<script lang="ts">
  import { friendly } from '../../play-errors';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import { ACTION_PENDING } from '../../pending-actions-logic';
  import { library } from '../../stores/library.svelte';
  import { pendingActions } from '../../stores/pending-actions.svelte';
  import Notice from '../patterns/Notice.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import AcquireDialog from './AcquireDialog.svelte';
  import GameSettingsMenu from './GameSettingsMenu.svelte';
  import HeaderStats from './HeaderStats.svelte';
  import MainAction from './MainAction.svelte';
  import PendingActionsNotice from './PendingActionsNotice.svelte';
  import PlayPrivatelyToggle from './PlayPrivatelyToggle.svelte';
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
  <StatusChips {game} {onresolve} />
</div>
<PlayPrivatelyToggle {game} />
<AcquireDialog bind:this={acquire} {game} />
<RefreshStatus {game} />
{#if game.stateDetail}
  <p>{game.stateDetail}</p>
{/if}
<PendingActionsNotice {game} />
{#if feedback?.error}
  {#if feedback.error.code === ACTION_PENDING && !pendingActions.unavailable}
    <ProblemRow
      message={friendly(feedback.error)}
      fixLabel="Review"
      onfix={() => pendingActions.open(game.id)}
    />
  {:else}
    <Notice tone="error" error={{ message: friendly(feedback.error), code: feedback.error.code }} />
  {/if}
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
