<script lang="ts">
  import { formatDate } from '../../format';
  import type { GameView } from '../../game';
  import { versions } from '../../stores/versions.svelte';
  import { updateState } from '../../version-logic';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';

  let { game }: { game: GameView } = $props();

  let check = $derived(game.versionCheck);
  let phase = $derived(updateState(game.version, check));
  let checking = $derived(versions.checking.get(game.id) === true);
  let busy = $derived(versions.busy.get(game.id) === true);
  let error = $derived(versions.checkError.get(game.id));
  let canUpdate = $derived(versions.updater.get(game.id) === true && phase === 'updateAvailable');
</script>

<Card>
  <h2>Latest version</h2>
  {#if check}
    <p class="build">
      <span class="mono">{check.latestBuildId}</span>
      {#if check.branch}<span class="mono muted">{check.branch}</span>{/if}
      {#if phase === 'updateAvailable'}
        <Pill tone="warn">Update available</Pill>
      {:else if phase === 'upToDate'}
        <Pill tone="installed">Up to date</Pill>
      {/if}
    </p>
    <p class="muted">Checked <span class="mono">{formatDate(check.checkedAt)}</span></p>
  {:else}
    <p class="muted">Not checked yet</p>
  {/if}
  {#if error}
    <p class={['note', error.kind === 'error' ? 'bad' : 'muted']} role="status">{error.text}</p>
  {/if}
  <div class="buttons">
    <Button size="sm" disabled={checking || busy} onclick={() => void versions.check(game.id)}>
      {checking ? 'Checking…' : 'Check now'}
    </Button>
    {#if game.installDir}
      <Button size="sm" variant="ghost" disabled={busy} onclick={() => void versions.backup(game.id)}>
        Take a snapshot of saves before updating
      </Button>
    {/if}
    {#if canUpdate}
      <Button size="sm" variant="primary" disabled={busy} onclick={() => void versions.update(game.id)}>
        Update
      </Button>
    {/if}
  </div>
</Card>

<style>
  h2 {
    margin-bottom: 0.5rem;
  }

  .build {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    font-variant-numeric: tabular-nums;
  }

  .note {
    margin-top: 0.5rem;
    font-size: 0.8125rem;
  }

  .bad {
    color: var(--status-error);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-top: 0.75rem;
  }
</style>
