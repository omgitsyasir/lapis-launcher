<script lang="ts">
  import { formatBytes } from '../../format';
  import type { KeptReason, UninstallCategory, UninstallPlan } from '../../play-types';
  import { GAME_STATUS } from '../../status';

  let { plan }: { plan: UninstallPlan } = $props();

  const CATEGORY: Record<UninstallCategory, string> = {
    Files: 'Game files',
    Saves: 'Saves',
    ConfigProfiles: 'Config profiles',
    Caches: 'Caches',
    Snapshots: 'Save history',
    Media: 'Artwork',
  };

  const REASON: Record<KeptReason, string> = {
    SharedFolder: 'other things are in the same folder',
    Link: 'it is a link, and links are never followed',
    UnresolvedRule: 'no folder on this device matches the save rule',
    Missing: 'it is already gone',
    Changed: 'it changed after the plan was made',
  };

  let total = $derived(plan.items.reduce((sum, item) => sum + item.bytes, 0));
</script>

<div class="plan">
  {#if plan.items.length}
    <h3>Will be deleted · {formatBytes(total)}</h3>
    <ul>
      {#each plan.items as item (item.category + item.path)}
        <li>
          <span class="muted">{CATEGORY[item.category]}</span>
          <span class="mono path">{item.path}</span>
          <span class="muted">{item.folder ? 'whole folder' : 'file'} · {formatBytes(item.bytes)}</span>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="muted">Nothing would be deleted with these choices.</p>
  {/if}
  {#if plan.kept.length}
    <h3>Stays</h3>
    <ul>
      {#each plan.kept as item (item.category + item.path)}
        <li>
          <span class="muted">{CATEGORY[item.category]}</span>
          <span class="mono path">{item.path}</span>
          <span class="muted">{REASON[item.reason]}</span>
        </li>
      {/each}
    </ul>
  {/if}
  {#if plan.safetySnapshot}
    <p class="muted">Your saves are recorded in the save history before anything is deleted.</p>
  {/if}
  <p class="muted">
    Afterwards: {plan.stateAfter === null
      ? 'the game is removed from the library'
      : `the game is ${GAME_STATUS[plan.stateAfter].label.toLowerCase()}`}.
  </p>
</div>

<style>
  .plan {
    display: grid;
    gap: 0.375rem;
    max-height: 14rem;
    overflow-y: auto;
    padding: 0.625rem;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    font-size: 0.8125rem;
  }

  h3 {
    font-size: 0.8125rem;
  }

  li {
    display: grid;
    gap: 0.125rem;
    padding: 0.375rem 0;
    border-top: 1px solid var(--border-subtle);
  }

  .path {
    overflow-wrap: anywhere;
  }
</style>
