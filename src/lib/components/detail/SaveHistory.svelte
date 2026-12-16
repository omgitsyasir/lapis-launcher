<script lang="ts">
  import Layers from 'lucide-svelte/icons/layers';
  import type { GameView } from '../../game';
  import { friendly } from '../../play-errors';
  import { PAGE, groupByDay, hiddenCount } from '../../save-history-logic';
  import { library } from '../../stores/library.svelte';
  import { saveNodes } from '../../stores/save-nodes.svelte';
  import { sync } from '../../stores/sync.svelte';
  import Notice from '../patterns/Notice.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import Button from '../ui/Button.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import SaveNodeRow from './SaveNodeRow.svelte';

  let { game }: { game: GameView } = $props();

  let shown = $state(PAGE);
  let nodes = $derived(saveNodes.of(game.id));
  let groups = $derived(groupByDay(nodes, sync.thisDevice?.deviceId ?? null, new Date(), shown));
  let hidden = $derived(hiddenCount(nodes.length, shown));
  let failed = $derived(saveNodes.errors.get(game.id));
  let readError = $derived(saveNodes.readErrors.get(game.id));
  let running = $derived(game.state === 'Running' || game.state === 'Suspended');
  let blocked = $derived(running || library.pending.has(game.id));

  $effect(() => {
    void saveNodes.read(game.id);
  });
</script>

{#if nodes.length || readError}
  <div class="block">
    <SettingsRow
      icon={Layers}
      title="Save history"
      description="Every save of this game, from all your devices, newest first."
    >
      {#snippet control()}{/snippet}
    </SettingsRow>
    {#if running}
      <p class="pad hint">Close the game to restore a save.</p>
    {/if}
    {#if readError && !nodes.length}
      <div class="pad">
        <ProblemRow
          message="The save history could not be read."
          code={readError.code}
          detail={readError.message}
          fixLabel="Try again"
          onfix={() => void saveNodes.read(game.id)}
        />
      </div>
    {/if}
    {#if failed}
      <div class="pad">
        <Notice tone="error" error={{ message: friendly(failed), code: failed.code }} />
      </div>
    {/if}
    {#each groups as group (group.key)}
      <section aria-label={group.label}>
        <h3 class="day">{group.label}</h3>
        <ul>
          {#each group.items as view (view.node.saveId)}
            <SaveNodeRow
              {view}
              {blocked}
              progress={saveNodes.fetching(game.id, view.node.saveId)}
              onrestore={() => void saveNodes.restore(game.id, view.node)}
              ondownload={() => void saveNodes.fetch(game.id, view.node.saveId)}
            />
          {/each}
        </ul>
      </section>
    {/each}
    {#if hidden > 0}
      <div class="pad more">
        <Button size="sm" onclick={() => (shown += PAGE)}>Show more ({hidden})</Button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .block {
    border-top: 1px solid var(--border-subtle);
  }

  .pad {
    padding: var(--space-2) var(--space-4);
  }

  .day {
    padding: var(--space-2) var(--space-4) 0;
    color: var(--text-muted);
    font-size: var(--text-xs);
    font-weight: 500;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
</style>
