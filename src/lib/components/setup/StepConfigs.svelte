<script lang="ts">
  import type { Wizard } from '../../stores/wizard.svelte';
  import ConfigPathsTab from '../edit/ConfigPathsTab.svelte';

  let { wiz }: { wiz: Wizard } = $props();
</script>

{#if wiz.gameId}
  <ConfigPathsTab gameId={wiz.gameId} bind:rules={wiz.configPaths} />
{/if}
