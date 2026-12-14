<script lang="ts">
  import { api, toEngineError } from '../../api';
  import type { ExeChoice as Choice } from '../../auto-detect';
  import type { ExeCandidate } from '../../compat-types';
  import { formatBytes } from '../../format';
  import { relativeToInstall } from '../../setup-logic';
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
  let error = $state<string | null>(null);
  let keeping = $derived(choice?.kind === 'keep');

  async function chooseOther(): Promise<void> {
    error = null;
    try {
      const picked = await api.pickExecutable(installDir);
      if (!picked) return;
      other = relativeToInstall(installDir, picked);
      choice = { kind: 'other', path: other };
    } catch (caught) {
      const failed = toEngineError(caught);
      error = `${failed.message} (${failed.code})`;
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
          <span class="muted mono">score {item.score}</span>
          {#if i === 0}<Pill tone="accent">Recommended</Pill>{/if}
        </span>
        {#if item.reasons.length}<span class="muted small">{item.reasons.join(' · ')}</span>{/if}
        <span class="muted small">{details(item)}</span>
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
    <p class="muted">{problem ?? 'No executables found'}</p>
  {/if}
  <Button size="sm" onclick={() => void chooseOther()}>Choose another…</Button>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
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
    gap: 0.5rem;
    margin: 0;
    padding: 0.75rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  legend {
    padding: 0 0.25rem;
    font-weight: 600;
  }

  .option {
    display: flex;
    align-items: flex-start;
    gap: 0.5rem;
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
    gap: 0.5rem;
  }

  .path {
    overflow-wrap: anywhere;
  }

  .small {
    font-size: 0.8125rem;
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    gap: 0.5rem;
  }

  .fields label {
    display: grid;
    gap: 0.25rem;
    font-size: 0.8125rem;
  }

  input[type='radio'] {
    margin-top: 0.25rem;
    accent-color: var(--accent);
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
