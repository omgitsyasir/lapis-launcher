<script lang="ts">
  import { untrack } from 'svelte';
  import X from 'lucide-svelte/icons/x';
  import { PRIVACY_CHOICES } from '../../discord-options';
  import { ruleNeeds, savedRules } from '../../discord-complete';
  import type { PrivacyRule, RuleKind } from '../../discord-types';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Button from '../ui/Button.svelte';
  import ChoiceSelect from './ChoiceSelect.svelte';

  type Props = {
    rules: PrivacyRule[];
    tags: string[];
    collections: string[];
    onchange: (rules: PrivacyRule[]) => void;
  };

  let { rules, tags, collections, onchange }: Props = $props();

  const KINDS = [
    { value: 'tag', label: 'Tag' },
    { value: 'collection', label: 'Collection' },
  ] as const;
  const uid = $props.id();

  // Rows with no value stay here, with a hint, but only finished rules are saved.
  let rows = $state<PrivacyRule[]>([]);
  $effect(() => {
    const given = $state.snapshot(rules) as PrivacyRule[];
    if (JSON.stringify(savedRules(untrack(() => $state.snapshot(rows) as PrivacyRule[]))) !== JSON.stringify(given)) {
      rows = structuredClone(given);
    }
  });
  const update = (next: PrivacyRule[]) => {
    rows = next;
    onchange(savedRules(next));
  };
  const edit = (index: number, change: Partial<PrivacyRule>) =>
    update(rows.map((rule, at) => (at === index ? { ...rule, ...change } : rule)));
  const remove = (index: number) => update(rows.filter((_, at) => at !== index));
  const add = () => update([...rows, { kind: 'tag', value: '', privacy: 'off' }]);
  const known = (kind: RuleKind) => (kind === 'tag' ? tags : collections);
</script>

<div class="rules">
  {#each rows as rule, index (index)}
    <div class="rule list-row">
      <ChoiceSelect
        label="Rule {index + 1} kind"
        value={rule.kind}
        choices={[...KINDS]}
        onchange={(kind) => edit(index, { kind })}
      />
      <input
        type="text"
        list={known(rule.kind).length > 0 ? `${uid}-${rule.kind}` : undefined}
        placeholder={rule.kind === 'tag' ? 'Tag' : 'Collection'}
        aria-label="Rule {index + 1} {rule.kind}"
        maxlength="64"
        value={rule.value}
        oninput={(event) => edit(index, { value: event.currentTarget.value })}
      />
      <ChoiceSelect
        label="Rule {index + 1} privacy level"
        value={rule.privacy}
        choices={PRIVACY_CHOICES}
        onchange={(privacy) => edit(index, { privacy })}
      />
      <Button variant="ghost" size="sm" icon={X} aria-label="Remove rule {index + 1}" onclick={() => remove(index)} />
      {#if ruleNeeds(rule)}<p class="hint need" role="status">{ruleNeeds(rule)}</p>{/if}
    </div>
  {:else}
    <EmptyState text="No rules yet. Give games with a tag or in a collection their own privacy level." hint="The first matching rule wins." />
  {/each}
  {#if tags.length > 0}
    <datalist id="{uid}-tag">{#each tags as name (name)}<option value={name}></option>{/each}</datalist>
  {/if}
  {#if collections.length > 0}
    <datalist id="{uid}-collection">{#each collections as name (name)}<option value={name}></option>{/each}</datalist>
  {/if}
  <div><Button size="sm" onclick={add}>Add rule</Button></div>
</div>

<style>
  .rules {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    width: 100%;
  }

  .rule {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .need {
    flex-basis: 100%;
  }

  .rule input {
    flex: 1 1 8rem;
    min-width: 0;
  }
</style>
