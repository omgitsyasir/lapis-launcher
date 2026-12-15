<script lang="ts">
  import { library } from '../../stores/library.svelte';
  import { setupFlow } from '../../stores/setup-flow.svelte';
  import SetupDialog from '../detail/SetupDialog.svelte';
  import WizardDialog from './WizardDialog.svelte';

  let manual = $state<SetupDialog>();
  let view = $derived(setupFlow.gameId ? library.find(setupFlow.gameId) : undefined);

  $effect(() => {
    if (setupFlow.mode === 'manual' && manual) manual.show();
  });
</script>

{#if setupFlow.reason}
  {#if setupFlow.mode === 'auto'}
    <!-- The add wizard learns its game id mid-flow; only a reason change remounts it. -->
    {#key setupFlow.reason + (setupFlow.reason === 'add' ? '' : setupFlow.gameId)}
      <WizardDialog id={setupFlow.reason === 'add' ? null : setupFlow.gameId} reason={setupFlow.reason} />
    {/key}
  {:else if view}
    <SetupDialog bind:this={manual} game={view} onclose={(saved) => setupFlow.finish(saved)} />
  {/if}
{/if}
