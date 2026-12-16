<script lang="ts">
  import { api } from '../../api';
  import { addPick, inDraft, stepSuggestions, warningText, type StepSuggestions } from '../../suggestion-logic';
  import type { Wizard } from '../../stores/wizard.svelte';
  import ConfigPathsTab from '../edit/ConfigPathsTab.svelte';
  import RuleSuggestionList from '../edit/RuleSuggestionList.svelte';
  import Notice from '../patterns/Notice.svelte';

  let { wiz }: { wiz: Wizard } = $props();

  // From suggest_rules (the game exists and was refreshed by now, so the store page's config
  // hints are in); the probe ran earlier and is only the fallback.
  let loaded = $state<StepSuggestions | null>(null);
  $effect(() => {
    const id = wiz.gameId;
    if (!id) return;
    void stepSuggestions(() => api.suggestRules(id), wiz.probe).then((found) => (loaded = found));
  });

  let found = $derived(loaded?.configPaths ?? []);
  let warning = $derived(warningText(loaded?.warnings ?? []));
  const held = () => ({ configPaths: wiz.configPaths });
</script>

{#if wiz.gameId}
  <RuleSuggestionList
    title="Suggested"
    items={found.map(({ rule, reason }) => ({
      label: rule.path, reason, added: inDraft(held(), { kind: 'config', rule }),
    }))}
    onadd={(index) => addPick(held(), { kind: 'config', rule: found[index].rule })}
  />
  {#if warning}
    <Notice tone="warn">{warning}</Notice>
  {/if}
  <ConfigPathsTab gameId={wiz.gameId} bind:rules={wiz.configPaths} />
{/if}
