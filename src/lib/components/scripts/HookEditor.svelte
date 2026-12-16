<script lang="ts">
  import {
    hookDraftProblem, SHELL_LABELS, type HookDraft, type HookMode,
  } from '../../script-draft';
  import type { Hook, ScriptShell } from '../../script-types';
  import Toggle from '../ui/Toggle.svelte';
  import HookTest from './HookTest.svelte';
  import Notice from '../patterns/Notice.svelte';

  type Props = {
    label: string;
    hook: Hook;
    draft: HookDraft;
    showRunGlobal: boolean;
    gameId: string | null;
  };

  let { label, hook, draft = $bindable(), showRunGlobal, gameId }: Props = $props();

  const MODES: { id: HookMode; label: string }[] = [
    { id: 'none', label: 'Off' },
    { id: 'inline', label: 'Inline script' },
    { id: 'file', label: 'File' },
  ];

  let problem = $derived(hookDraftProblem($state.snapshot(draft)));
</script>

<fieldset>
  <legend>{label}</legend>
  <div class="modes" role="radiogroup" aria-label="{label} script type">
    {#each MODES as mode (mode.id)}
      <label class="inline">
        <input type="radio" name="mode-{hook}-{gameId ?? 'global'}" value={mode.id} bind:group={draft.mode} />
        {mode.label}
      </label>
    {/each}
  </div>

  {#if draft.mode === 'inline'}
    <label>
      Shell
      <select bind:value={draft.shell} aria-label="{label} shell">
        {#each Object.entries(SHELL_LABELS) as [id, name] (id)}
          <option value={id as ScriptShell}>{name}</option>
        {/each}
      </select>
    </label>
    <textarea class="mono" rows="4" spellcheck="false" aria-label="{label} script" bind:value={draft.text}></textarea>
  {:else if draft.mode === 'file'}
    <label>
      Script file
      <input class="mono" type="text" placeholder="C:\Tools\prepare.ps1" bind:value={draft.path} />
    </label>
  {/if}

  {#if draft.mode !== 'none'}
    <label>
      Timeout
      <input type="text" inputmode="numeric" placeholder="Default" aria-label="{label} timeout" bind:value={draft.timeout} />
      <span class="muted">1-600 s</span>
    </label>
    <div class="switch">
      <Toggle label="{label}: continue if it fails" checked={draft.continueOnError} onchange={(on) => (draft.continueOnError = on)} />
      Continue if it fails
    </div>
  {/if}

  {#if showRunGlobal}
    <div class="switch">
      <Toggle label="{label}: run global scripts too" checked={draft.runGlobal} onchange={(on) => (draft.runGlobal = on)} />
      Run global scripts too
    </div>
    {#if draft.mode === 'none' && !draft.runGlobal}
      <p class="muted">With this off and no script here, the global script for this step does not run for this game.</p>
    {/if}
  {/if}

  {#if problem}
    <Notice tone="error">{problem}</Notice>
  {/if}
  <HookTest {gameId} {hook} {draft} />
</fieldset>

<style>
  fieldset {
    display: grid;
    gap: var(--space-2);
    margin: 0 0 var(--space-4);
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  legend {
    padding: 0 var(--space-1);
    font-weight: 600;
  }

  .modes {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-4);
  }

  label {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
  }

  label.inline {
    font-size: 0.875rem;
  }

  textarea {
    width: 100%;
    resize: vertical;
  }

  .switch {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: 0.875rem;
  }
</style>
