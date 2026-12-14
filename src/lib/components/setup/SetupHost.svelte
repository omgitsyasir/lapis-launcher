<script lang="ts">
  import { library } from '../../stores/library.svelte';
  import { setupFlow } from '../../stores/setup-flow.svelte';
  import SetupDialog from '../detail/SetupDialog.svelte';
  import AutoSetupDialog from './AutoSetupDialog.svelte';

  let manual = $state<SetupDialog>();
  let view = $derived(setupFlow.gameId ? library.find(setupFlow.gameId) : undefined);

  $effect(() => {
    if (setupFlow.mode === 'manual' && manual) manual.show();
  });
</script>

{#if setupFlow.gameId}
  {#if setupFlow.mode === 'auto'}
    {#key setupFlow.gameId}
      <AutoSetupDialog id={setupFlow.gameId} reason={setupFlow.reason ?? 'setup'} />
    {/key}
  {:else if view}
    <SetupDialog bind:this={manual} game={view} onclose={(saved) => setupFlow.finish(saved)} />
  {/if}
{/if}
