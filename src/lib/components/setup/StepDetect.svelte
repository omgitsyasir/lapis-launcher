<script lang="ts">
  import type { Wizard } from '../../stores/wizard.svelte';
  import CompatSummary from './CompatSummary.svelte';

  let { wiz }: { wiz: Wizard } = $props();
</script>

{#if wiz.busy === 'detecting'}
  <p class="muted" role="status">Detecting programs, save locations and compatibility…</p>
{:else}
  <p>
    {wiz.probe?.exeCandidates.length ?? 0} program(s) found in
    <span class="mono">{wiz.installDir}</span>.
  </p>
  {#if wiz.probeProblem}<p class="muted">Detection problem: {wiz.probeProblem}</p>{/if}
  <CompatSummary probe={wiz.probe} />
{/if}
