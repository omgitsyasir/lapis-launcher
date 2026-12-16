<script lang="ts">
  import { onMount } from 'svelte';
  import {
    hookDraftProblem, HOOKS, HOOK_LABELS, scriptsDraftFrom, scriptsFromDraft, type ScriptsDraft,
  } from '../../script-draft';
  import { scripts } from '../../stores/scripts.svelte';
  import HookEditor from '../scripts/HookEditor.svelte';
  import Button from '../ui/Button.svelte';
  import ShieldCheck from 'lucide-svelte/icons/shield-check';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Notice from '../patterns/Notice.svelte';

  let draft = $state<ScriptsDraft>(scriptsDraftFrom(undefined));
  let loaded = $state(false);

  let saved = $derived(scriptsDraftFrom($state.snapshot(scripts.settings?.global)));
  let changed = $derived(JSON.stringify($state.snapshot(draft)) !== JSON.stringify(saved));
  let problem = $derived(HOOKS.some((hook) => hookDraftProblem($state.snapshot(draft[hook])) !== null));

  onMount(async () => {
    await scripts.load();
    draft = scriptsDraftFrom($state.snapshot(scripts.settings?.global));
    loaded = true;
  });

  async function save(): Promise<void> {
    await scripts.saveGlobal(scriptsFromDraft($state.snapshot(draft)));
  }
</script>

<SettingsSection title="Permission">
  <SettingsRow
    title="Allow game scripts"
    icon={ShieldCheck}
    description="Scripts run with your account's rights before and after a game. Only add scripts you trust."
  >
    {#snippet control()}
      <Toggle
        label="Allow game scripts"
        checked={scripts.settings?.enabled ?? false}
        onchange={(on) => void scripts.setEnabled(on)}
      />
    {/snippet}
  </SettingsRow>
</SettingsSection>

<SettingsSection title="Global scripts" description="Run for every game unless the game turns Run global scripts too off.">
  <div class="hooks">
    {#if loaded}
      {#each HOOKS as hook (hook)}
        <HookEditor
          label={HOOK_LABELS[hook]}
          {hook}
          bind:draft={draft[hook]}
          showRunGlobal={false}
          gameId={null}
        />
      {/each}
    {/if}
  </div>
</SettingsSection>
<p>
  <Button variant="primary" disabled={!changed || problem || scripts.busy} onclick={() => void save()}>
    Save global scripts
  </Button>
</p>
{#if scripts.error}
  <Notice tone="error" error={scripts.error} />
{/if}

<style>
  .hooks {
    padding: var(--space-4) var(--space-4) 0;
  }
</style>
