<script lang="ts">
  import { api } from '../../api';
  import { addPick, inDraft, stepSuggestions, warningText, type StepSuggestions } from '../../suggestion-logic';
  import type { Wizard } from '../../stores/wizard.svelte';
  import AchievementSourcesTab from '../edit/AchievementSourcesTab.svelte';
  import RuleSuggestionList from '../edit/RuleSuggestionList.svelte';
  import Notice from '../patterns/Notice.svelte';

  let { wiz }: { wiz: Wizard } = $props();

  // From suggest_rules (the game exists and was refreshed by now); the probe is the fallback.
  let loaded = $state<StepSuggestions | null>(null);
  $effect(() => {
    const id = wiz.gameId;
    if (!id) return;
    void stepSuggestions(() => api.suggestRules(id), wiz.probe).then((found) => (loaded = found));
  });

  let found = $derived(loaded?.achievementSources ?? []);
  let warning = $derived(warningText(loaded?.warnings ?? []));
  const held = () => ({ achievementSources: wiz.achievementSources });
</script>

{#if wiz.gameId}
  <RuleSuggestionList
    title="Suggested"
    items={found.map(({ rule, reason }) => ({
      label: rule.path, reason, added: inDraft(held(), { kind: 'achievement', rule }),
    }))}
    onadd={(index) => addPick(held(), { kind: 'achievement', rule: found[index].rule })}
  />
  {#if warning}
    <Notice tone="warn">{warning}</Notice>
  {/if}
  <AchievementSourcesTab gameId={wiz.gameId} bind:sources={wiz.achievementSources} />
{/if}
