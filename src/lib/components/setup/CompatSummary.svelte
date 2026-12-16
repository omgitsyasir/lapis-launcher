<script lang="ts">
  import type { CompatProbe } from '../../compat-types';
  import { featureRows } from '../../compat-logic';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Pill from '../ui/Pill.svelte';

  let { probe }: { probe: CompatProbe | null } = $props();

  const word = (ok: boolean | null): string => (ok === null ? 'unknown' : ok ? 'yes' : 'no');
</script>

<fieldset>
  <legend>Compatibility</legend>
  {#if !probe}
    <EmptyState text="Not checked." />
  {:else}
    <p>
      {#if probe.steamworks}
        Steamworks: <span class="mono">{probe.steamworks.dll}</span>
        {probe.steamworks.dllVersion ?? ''}
        {probe.steamworks.sdkVersion ? `(SDK ${probe.steamworks.sdkVersion})` : ''}
      {:else}
        No Steamworks DLL found
      {/if}
    </p>
    <ul class="features">
      {#each featureRows(probe) as row (row.label)}
        <li><span class="muted">{row.label}</span> {word(row.ok)}</li>
      {/each}
    </ul>
    <div class="pills">
      {#each probe.antiCheat as name (name)}<Pill tone="error">{name}</Pill>{/each}
      {#each probe.launchers as name (name)}<Pill tone="warn">{name}</Pill>{/each}
    </div>
    <p class="hint">
      {probe.willUseEmu ? 'Storefront emulator will be used' : 'Storefront emulator not used'}
    </p>
  {/if}
</fieldset>

<style>
  fieldset {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  legend {
    padding: 0 var(--space-1);
    font-family: var(--font-heading);
    font-size: 0.9375rem;
    font-weight: 600;
    line-height: 1.2;
  }

  .features {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-4);
    list-style: none;
    padding: 0;
    font-size: var(--text-sm);
  }

  .pills {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
