<script lang="ts">
  import { onMount } from 'svelte';
  import type { EditDraft } from '../../edit-logic';
  import { HOOKS, HOOK_LABELS } from '../../script-draft';
  import { scripts } from '../../stores/scripts.svelte';
  import type { GameEntity } from '../../types';
  import HookEditor from '../scripts/HookEditor.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  type Props = { draft: EditDraft; game: GameEntity };

  let { draft = $bindable(), game }: Props = $props();

  onMount(() => {
    if (scripts.settings === null) void scripts.load();
  });
</script>

<div class="stack">
  {#if scripts.settings && !scripts.settings.enabled}
    <Notice tone="info" boxed>
      Game scripts are turned off, so these are saved but will not run at launch.
      <Button size="sm" onclick={() => scripts.show()}>Open Settings › Scripts</Button>
    </Notice>
  {/if}
  {#if game.installDir === null}
    <EmptyState text="Testing needs the game installed." />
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
    gap: var(--space-1);
  }
</style>
