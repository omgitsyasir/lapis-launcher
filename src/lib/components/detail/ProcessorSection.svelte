<script lang="ts">
  import type { GameView } from '../../game';
  import { exeOptions } from '../../processor-logic';
  import { compat } from '../../stores/compat.svelte';
  import { processor } from '../../stores/processor.svelte';
  import Cpu from 'lucide-svelte/icons/cpu';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Button from '../ui/Button.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import ProcessorStatusLine from './ProcessorStatusLine.svelte';

  let { game }: { game: GameView } = $props();

  $effect(() => {
    if (!processor.settings) void processor.load();
  });
  $effect(() => {
    if (!compat.cache.has(game.id)) void compat.load(game.id);
  });

  let tools = $derived(processor.settings?.tools ?? []);
  let config = $derived(game.processor);
  let enabled = $derived(config?.enabled ?? false);
  let toolId = $derived(
    tools.find((tool) => tool.id === config?.toolId)?.id ?? tools[0]?.id ?? '',
  );
  let options = $derived(
    exeOptions(game.primaryExe, compat.cache.get(game.id)?.probe?.exeCandidates ?? []),
  );
  let exe = $derived(config?.exe ?? null);
  // A saved exe the probe no longer lists still shows, so the select does not lie.
  let shown = $derived(
    exe !== null && !options.some((option) => option.value === exe)
      ? [...options, { value: exe, label: exe }]
      : options,
  );
  let idle = $derived(
    game.state !== 'Running' && game.state !== 'Suspended' &&
      !processor.running.has(game.id) && !processor.pending.has(game.id),
  );

  const apply = (next: { enabled?: boolean; toolId?: string; exe?: string | null }) =>
    void processor.setGame(game.id, {
      enabled: next.enabled ?? enabled,
      toolId: next.toolId ?? (toolId || null),
      exe: next.exe === undefined ? exe : next.exe,
    });
</script>

<div class="block">
  <SettingsRow
    icon={Cpu}
    title="Processor"
    description="Runs a tool on a copy of the game's executable before it starts; the result is used when the game starts."
  >
    {#snippet control()}
      {#if processor.settings && tools.length === 0}
        <Button size="sm" onclick={() => processor.show()}>Open Settings</Button>
      {:else if processor.settings}
        <Toggle
          checked={enabled}
          label="Run the Processor for this game"
          disabled={!idle}
          onchange={(on) => apply({ enabled: on })}
        />
      {/if}
    {/snippet}
  </SettingsRow>
  <div class="body">
    {#if processor.settings && tools.length === 0}
      <EmptyState text="No tool set up." />
    {:else if processor.settings}
      <div class="selects">
        <label>
          <span class="hint">Tool</span>
          <select
            disabled={!idle || !enabled}
            value={toolId}
            onchange={(event) => apply({ toolId: event.currentTarget.value })}
          >
            {#each tools as tool (tool.id)}<option value={tool.id}>{tool.name}</option>{/each}
          </select>
        </label>
        <label>
          <span class="hint">Executable</span>
          <select
            disabled={!idle || !enabled}
            value={exe ?? ''}
            onchange={(event) => apply({ exe: event.currentTarget.value || null })}
          >
            {#each shown as option (option.value ?? '')}
              <option value={option.value ?? ''}>{option.label}</option>
            {/each}
          </select>
        </label>
      </div>
      <ProcessorStatusLine {game} {tools} {idle} />
    {:else}
      <EmptyState status text="Reading…" />
    {/if}
  </div>
</div>

<style>
  .block:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }

  .body {
    display: grid;
    gap: var(--space-3);
    padding: 0 var(--space-4) var(--space-4);
  }

  .selects {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
  }

  label {
    display: grid;
    flex: 1 1 14rem;
    gap: var(--space-1);
  }
</style>
