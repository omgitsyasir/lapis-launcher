<script lang="ts">
  import { onMount } from 'svelte';
  import type { EditDraft } from '../../edit-logic';
  import { HOOKS, HOOK_LABELS } from '../../script-draft';
  import { scripts } from '../../stores/scripts.svelte';
  import type { GameEntity } from '../../types';
  import HookEditor from '../scripts/HookEditor.svelte';
  import Button from '../ui/Button.svelte';

  type Props = { draft: EditDraft; game: GameEntity };

  let { draft = $bindable(), game }: Props = $props();

  onMount(() => {
    if (scripts.settings === null) void scripts.load();
  });
</script>

<div class="stack">
  {#if scripts.settings && !scripts.settings.enabled}
    <p class="notice" role="note">
      Game scripts are turned off, so these are saved but will not run at launch.
      <Button size="sm" onclick={() => scripts.show()}>Open Settings &gt; Scripts</Button>
    </p>
  {/if}
  {#if game.installDir === null}
    <p class="muted">Testing needs the game installed.</p>
  {/if}
  {#each HOOKS as hook (hook)}
    <HookEditor
      label={HOOK_LABELS[hook]}
      {hook}
      bind:draft={draft.scripts[hook]}
      showRunGlobal={true}
      gameId={game.id}
    />
  {/each}
</div>

<style>
  .stack {
    display: grid;
    gap: 0.25rem;
  }

  .notice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem;
    margin-bottom: 0.75rem;
    padding: 0.5rem 0.75rem;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }
</style>
