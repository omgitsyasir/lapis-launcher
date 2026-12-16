<script lang="ts">
  import type { GameView } from '../../game';
  import { exeOptions } from '../../processor-logic';
  import { compat } from '../../stores/compat.svelte';
  import { processor } from '../../stores/processor.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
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

<Card>
  <h2>Executable Processor</h2>
  {#if processor.settings && tools.length === 0}
    <EmptyState text="No tool set up." />
    <p><Button size="sm" onclick={() => processor.show()}>Open Settings</Button></p>
  {:else if processor.settings}
    <p class="hint">
      Runs a tool on a copy of the game's executable; the result is used when the game starts.
    </p>
    <div class="row">
      <Toggle
        checked={enabled}
        label="Run the Executable Processor for this game"
        disabled={!idle}
        onchange={(on) => apply({ enabled: on })}
      />
      <span>Run the Executable Processor for this game</span>
    </div>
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
</Card>

<style>
  h2 {
    margin-bottom: var(--space-2);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin: var(--space-3) 0;
  }

  .selects {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }

  label {
    display: grid;
    flex: 1 1 14rem;
    gap: var(--space-1);
  }
</style>
