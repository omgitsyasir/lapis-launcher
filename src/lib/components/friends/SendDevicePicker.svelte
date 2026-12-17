<script lang="ts">
  import type { SendDevice } from '../../friend-send';
  import { friendSend, type SendTarget } from '../../stores/friend-send.svelte';
  import Pill from '../ui/Pill.svelte';

  let { target }: { target: SendTarget } = $props();

  const plan = $derived(target.plan);
  const userId = $derived(target.row.userId);
  const reachable = (device: SendDevice): boolean => device.reach === 'direct' || device.reach === 'relayed';
  const chipText = (device: SendDevice): string => device.connection ?? 'Not known';
</script>

{#snippet chip(device: SendDevice)}
  <Pill tone={device.reach === 'direct' ? 'installed' : device.reach === 'relayed' ? 'warn' : 'neutral'}>
    {chipText(device)}
  </Pill>
  {#if device.reach === 'relayed'}<span class="hint">via relay, may be slower</span>{/if}
{/snippet}

{#if plan.verdict === 'ready' && plan.reachable[0]}
  {@const device = plan.reachable[0]}
  <p class="goes">
    <span>Goes to {device.label}, the one that is online.</span>
    {@render chip(device)}
  </p>
{:else if plan.verdict === 'pick'}
  <fieldset>
    <legend>Send to which device?</legend>
    {#each plan.devices as device (device.deviceId)}
      <label class={['option', !reachable(device) && 'off']}>
        <input
          type="radio"
          name="send-device-{userId}"
          value={device.deviceId}
          checked={friendSend.chosen[userId] === device.deviceId}
          disabled={!reachable(device)}
          onchange={() => (friendSend.chosen[userId] = device.deviceId)}
        />
        <span>{device.label}</span>
        {@render chip(device)}
      </label>
    {/each}
  </fieldset>
{/if}

<style>
  .goes {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
  }

  fieldset {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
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
