<script lang="ts">
  import type { SendTarget } from '../../stores/friend-send.svelte';
  import Pill from '../ui/Pill.svelte';

  let { target }: { target: SendTarget } = $props();

  const device = $derived(target.plan.verdict === 'ready' ? target.plan.reachable[0] : undefined);
</script>

{#if device}
  <p class="goes">
    <span>Goes to {device.label}, the one that is online.</span>
    <Pill tone={device.reach === 'direct' ? 'installed' : 'warn'}>{device.connection}</Pill>
    {#if device.reach === 'relayed'}<span class="hint">via relay, may be slower</span>{/if}
  </p>
{/if}

<style>
  .goes {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
  }
</style>
