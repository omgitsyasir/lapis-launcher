<script lang="ts">
  import type { ProcessorOptions } from '../../auto-detect';
  import { processorLabel } from '../../compat-logic';
  import type { ProcessorStatus } from '../../compat-types';
  import { processor } from '../../stores/processor.svelte';
  import Button from '../ui/Button.svelte';
  import Toggle from '../ui/Toggle.svelte';

  type Props = {
    options: ProcessorOptions;
    status: ProcessorStatus | null;
    choice: { enabled: boolean; toolId: string | null };
  };

  let { options, status, choice = $bindable() }: Props = $props();
</script>

<fieldset>
  <legend>Executable Processor</legend>
  {#if !options.configured}
    <p class="muted">No Executable Processor tool is set up</p>
    <div>
      <Button variant="ghost" size="sm" onclick={() => processor.show()}>Open Settings</Button>
    </div>
  {:else}
    <div class="row">
      <Toggle
        checked={choice.enabled}
        label="Run the Executable Processor for this game"
        onchange={(enabled) => (choice = { ...choice, enabled })}
      />
      <span>Run the Executable Processor for this game</span>
    </div>
    <select
      aria-label="Executable Processor tool"
      disabled={!choice.enabled}
      value={choice.toolId ?? ''}
      onchange={(event) => (choice = { ...choice, toolId: event.currentTarget.value || null })}
    >
      {#each options.tools as tool (tool.id)}<option value={tool.id}>{tool.name}</option>{/each}
    </select>
    <p class="muted">Status: {processorLabel(status)}</p>
  {/if}
</fieldset>

<style>
  fieldset {
    display: grid;
    gap: 0.5rem;
    margin: 0;
    padding: 0.75rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  legend {
    padding: 0 0.25rem;
    font-weight: 600;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }
</style>
