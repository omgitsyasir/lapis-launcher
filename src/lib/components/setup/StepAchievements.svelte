<script lang="ts">
  import type { Wizard } from '../../stores/wizard.svelte';
  import AchievementSourcesTab from '../edit/AchievementSourcesTab.svelte';

  let { wiz }: { wiz: Wizard } = $props();
</script>

{#if wiz.gameId}
  <AchievementSourcesTab gameId={wiz.gameId} bind:sources={wiz.achievementSources} />
{/if}
