<script lang="ts">
  import type { CompatProbe } from '../../compat-types';
  import { featureRows } from '../../compat-logic';
  import Pill from '../ui/Pill.svelte';

  let { probe }: { probe: CompatProbe | null } = $props();

  const word = (ok: boolean | null): string => (ok === null ? 'unknown' : ok ? 'yes' : 'no');
</script>

<fieldset>
  <legend>Compatibility</legend>
  {#if !probe}
    <p class="muted">Not checked.</p>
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
    <p class="muted">
      {probe.willUseEmu ? 'Storefront emulator will be used' : 'Storefront emulator not used'}
    </p>
  {/if}
</fieldset>

<style>
  fieldset {
    display: grid;
    gap: 0.375rem;
    margin: 0;
    padding: 0.75rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  legend {
    padding: 0 0.25rem;
    font-weight: 600;
  }

  .features {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem 1rem;
    list-style: none;
    padding: 0;
    font-size: 0.8125rem;
  }

  .pills {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
  }
</style>
