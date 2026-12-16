<script lang="ts">
  import type { Wizard } from '../../stores/wizard.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import CompatSummary from './CompatSummary.svelte';

  let { wiz }: { wiz: Wizard } = $props();
</script>

{#if wiz.busy === 'detecting'}
  <EmptyState status text="Detecting programs, save locations and compatibility…" />
{:else}
  <p>
    {wiz.probe?.exeCandidates.length ?? 0} program(s) found in
    <span class="mono">{wiz.installDir}</span>.
  </p>
  {#if wiz.probeProblem}<p class="hint">Detection problem: {wiz.probeProblem}</p>{/if}
  <CompatSummary probe={wiz.probe} />
{/if}
