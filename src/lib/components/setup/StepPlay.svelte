<script lang="ts">
  import { primaryOf, rankCandidates } from '../../auto-detect';
  import type { Wizard } from '../../stores/wizard.svelte';
  import ExeChoice from './ExeChoice.svelte';
  import ProcessorChoice from './ProcessorChoice.svelte';

  let { wiz }: { wiz: Wizard } = $props();
</script>

<ExeChoice
  candidates={rankCandidates(wiz.probe)} installDir={wiz.installDir.trim() || null}
  current={primaryOf(wiz.game?.actions ?? [])?.executable ?? null}
  problem={wiz.probeProblem} bind:choice={wiz.exe} bind:name={wiz.name} bind:args={wiz.args}
/>
<ProcessorChoice
  options={wiz.options} status={wiz.game?.processor?.status ?? null} bind:choice={wiz.processor}
/>
