<script lang="ts">
  import { api, toEngineError } from '../../api';
  import type { ExeChoice as Choice } from '../../auto-detect';
  import type { ExeCandidate } from '../../compat-types';
  import { formatBytes } from '../../format';
  import { relativeToInstall } from '../../setup-logic';
  import type { EngineError } from '../../types';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import ArgPreview from './ArgPreview.svelte';

  type Props = {
    candidates: ExeCandidate[];
    installDir: string | null;
    /** The game's current Play executable, if it has one. */
    current: string | null;
    /** Why detection found nothing, when it failed. */
    problem: string | null;
    choice: Choice | null;
    name: string;
    args: string;
  };

  let {
    candidates, installDir, current, problem, choice = $bindable(), name = $bindable(),
    args = $bindable(),
  }: Props = $props();

  let other = $state<string | null>(null);
  let error = $state<EngineError | null>(null);
  let keeping = $derived(choice?.kind === 'keep');

  async function chooseOther(): Promise<void> {
    error = null;
    try {
      const picked = await api.pickExecutable(installDir);
      if (!picked) return;
      other = relativeToInstall(installDir, picked);
      choice = { kind: 'other', path: other };
    } catch (caught) {
      error = toEngineError(caught);
    }
  }

  const details = (item: ExeCandidate): string =>
    [item.productName, item.fileVersion, formatBytes(item.sizeBytes)].filter(Boolean).join(' · ');
</script>

<fieldset>
  <legend>Program that starts the game</legend>
  {#if current}
    <label class="option">
      <input type="radio" name="auto-exe" checked={keeping} onchange={() => (choice = { kind: 'keep' })} />
      <span>Keep current: <span class="mono">{current}</span></span>
    </label>
  {/if}
  {#each candidates as item, i (item.path)}
    <label class="option">
      <input
        type="radio"
        name="auto-exe"
        checked={choice?.kind === 'candidate' && choice.path === item.path}
        onchange={() => (choice = { kind: 'candidate', path: item.path })}
      />
      <span class="body">
        <span class="line">
          <span class="mono path">{item.path}</span>
          <span class="hint mono">score {item.score}</span>
          {#if i === 0}<Pill tone="accent">Recommended</Pill>{/if}
        </span>
        {#if item.reasons.length}<span class="hint">{item.reasons.join(' · ')}</span>{/if}
        <span class="hint">{details(item)}</span>
      </span>
    </label>
  {/each}
  {#if other}
    <label class="option">
      <input type="radio" name="auto-exe" checked={choice?.kind === 'other'} onchange={() => other && (choice = { kind: 'other', path: other })} />
      <span class="mono path">{other}</span>
    </label>
  {/if}
  {#if candidates.length === 0}
    <EmptyState text={problem ?? 'No executables found.'} />
  {/if}
  <Button size="sm" onclick={() => void chooseOther()}>Choose another…</Button>
  {#if error}<Notice tone="error" {error} />{/if}
  <div class="fields">
    <label>
      Name
      <input type="text" bind:value={name} disabled={keeping || !choice} />
    </label>
    <label>
      Arguments (optional)
      <input type="text" class="mono" bind:value={args} disabled={keeping || !choice} />
    </label>
  </div>
  {#if !keeping}<ArgPreview text={args} />{/if}
</fieldset>

<style>
  fieldset {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  legend {
    padding: 0 var(--space-1);
    font-family: var(--font-heading);
    font-size: 0.9375rem;
    font-weight: 600;
    line-height: 1.2;
  }

  .option {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .body {
    display: grid;
    gap: 0.125rem;
    min-width: 0;
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .path {
    overflow-wrap: anywhere;
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    gap: var(--space-2);
  }

  .fields label {
    display: grid;
    gap: var(--space-1);
    font-size: var(--text-sm);
  }

  input[type='radio'] {
    margin-top: var(--space-1);
  }
</style>
