<script lang="ts">
  import { formatBytes } from '../../format';
  import { friendSend } from '../../stores/friend-send.svelte';
  import { library } from '../../stores/library.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';

  const games = $derived(library.games.filter((game) => game.canShareP2P));
  const running = (state: string): boolean => state === 'Running' || state === 'Suspended';
</script>

{#if games.length === 0}
  <EmptyState text="No game here can be sent yet." hint="Only installed games can be sent, and peer-to-peer has to be on." />
{:else}
  <fieldset>
    <legend>Which game?</legend>
    {#each games as game (game.id)}
      <label class={['option', running(game.state) && 'off']}>
        <input type="radio" name="send-game" value={game.id} bind:group={friendSend.game} disabled={running(game.state)} />
        <span>{game.title}</span>
        {#if game.sizeBytes !== null}<span class="muted">{formatBytes(game.sizeBytes)}</span>{/if}
        {#if running(game.state)}<span class="hint">Close the game to send it.</span>{/if}
      </label>
    {/each}
  </fieldset>
{/if}

<style>
  fieldset {
    display: grid;
    gap: var(--space-2);
    max-height: 14rem;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    border: 0;
  }

  legend {
    padding: 0;
    margin-bottom: var(--space-1);
    font-weight: 600;
  }

  .option {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .option.off {
    color: var(--text-muted);
  }

  input {
    accent-color: var(--accent);
  }
</style>
