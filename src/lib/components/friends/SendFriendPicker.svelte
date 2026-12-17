<script lang="ts">
  import { sendableFirst, VERDICT_CHIP } from '../../friend-send';
  import { friendSend, type SendTarget } from '../../stores/friend-send.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Pill from '../ui/Pill.svelte';
  import SendDevicePicker from './SendDevicePicker.svelte';
  import SendNotReady from './SendNotReady.svelte';

  const sendable = (target: SendTarget): boolean => target.plan.verdict === 'ready' || target.plan.verdict === 'pick';
  const ordered = $derived(sendableFirst(friendSend.targets));
</script>

{#if friendSend.targets.length === 0}
  <EmptyState text="No friends to send to yet." />
{:else}
  <fieldset>
    <legend>Send to whom?</legend>
    {#each ordered as target (target.row.userId)}
      {@const status = VERDICT_CHIP[target.plan.verdict]}
      <div class="friend">
        <label class={['option', !sendable(target) && 'off']}>
          <input
            type="checkbox"
            bind:group={friendSend.ticked}
            value={target.row.userId}
            disabled={!sendable(target)}
          />
          <span class="name">{target.row.label}</span>
          <span class="hint">{target.row.lastSeenText}</span>
          <Pill tone={status.tone}>{status.label}</Pill>
        </label>
        {#if !sendable(target)}
          <div class="under">
            <SendNotReady name={target.row.label} verdict={target.plan.verdict} reason={target.plan.reason} />
          </div>
        {:else if friendSend.ticked.includes(target.row.userId)}
          <div class="under"><SendDevicePicker {target} /></div>
        {/if}
      </div>
    {/each}
  </fieldset>
{/if}

<style>
  fieldset {
    display: grid;
    gap: var(--space-3);
    max-height: 20rem;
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

  .option.off .name {
    color: var(--text-muted);
  }

  .under {
    margin: var(--space-1) 0 0 1.5rem;
  }

  input {
    accent-color: var(--accent);
  }
</style>
