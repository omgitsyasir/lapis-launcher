<script lang="ts">
  import { formatDate } from '../../format';
  import type { GameView } from '../../game';
  import { processorView } from '../../processor-logic';
  import type { ProcessorTool } from '../../processor-types';
  import { processor } from '../../stores/processor.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';

  let { game, tools, idle }: { game: GameView; tools: ProcessorTool[]; idle: boolean } = $props();

  let view = $derived(processorView(game.processor, processor.running.has(game.id)));
  let record = $derived(game.processor?.record ?? null);
  let toolName = $derived.by(() => {
    const id = game.processor?.toolId;
    return id ? (tools.find((tool) => tool.id === id)?.name ?? id) : null;
  });
  let canRerun = $derived(idle && game.processor?.enabled === true && game.installDir !== null);
</script>

<div class="line">
  <Pill tone={view.tone}>{view.label}</Pill>
  {#if toolName}<span class="muted">{toolName}</span>{/if}
  {#if record}<span class="muted mono">{formatDate(record.ranAt)}</span>{/if}
  <span class="spacer"></span>
  <Button size="sm" disabled={!canRerun} onclick={() => void processor.rerun(game.id)}>Re-run</Button>
  <Button size="sm" variant="ghost" disabled={!idle || record === null} onclick={() => void processor.clear(game.id)}>
    Clear cache
  </Button>
</div>
<p class="message" role="status" aria-live="polite">{view.message ?? ''}</p>

<style>
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }

  .spacer {
    flex: 1;
  }

  .message {
    color: var(--status-error);
    font-size: 0.8125rem;
    overflow-wrap: anywhere;
  }

  .message:empty {
    display: none;
  }
</style>
