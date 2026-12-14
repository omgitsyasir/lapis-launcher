<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { api, toEngineError } from '../../api';
  import {
    buildApplyPlan, defaultExeChoice, primaryOf, processorOptions, rankCandidates, suggestionRows,
    type ExeChoice as Choice,
  } from '../../auto-detect';
  import type { CompatProbe, SaveSuggestions } from '../../compat-types';
  import type { ProcessorSettings } from '../../processor-types';
  import { activity } from '../../stores/activity.svelte';
  import { library } from '../../stores/library.svelte';
  import { toasts } from '../../stores/toasts.svelte';
  import { setupFlow, type SetupReason } from '../../stores/setup-flow.svelte';
  import type { GameEntity } from '../../types';
  import Button from '../ui/Button.svelte';
  import CompatSummary from './CompatSummary.svelte';
  import ExeChoice from './ExeChoice.svelte';
  import ProcessorChoice from './ProcessorChoice.svelte';
  import SaveSuggestionList from './SaveSuggestionList.svelte';

  let { id, reason }: { id: string; reason: SetupReason } = $props();

  type Phase = 'loading' | 'folder' | 'detecting' | 'review' | 'applying';

  let dialog = $state<HTMLDialogElement>();
  let opener: HTMLElement | null = null;
  let finished = false;
  // An Apply failed after something was written: the flow still counts as applied.
  let wrote = false;
  let phase = $state<Phase>('loading');
  let game = $state<GameEntity | null>(null);
  let probe = $state<CompatProbe | null>(null);
  let probeProblem = $state<string | null>(null);
  let suggestions = $state<SaveSuggestions | null>(null);
  let suggestProblem = $state<string | null>(null);
  let settings = $state<ProcessorSettings | null>(null);
  let exe = $state<Choice | null>(null);
  let name = $state('Play');
  let args = $state('');
  let picked = $state<number[]>([]);
  let processor = $state<{ enabled: boolean; toolId: string | null }>({ enabled: false, toolId: null });
  let error = $state<string | null>(null);

  let title = $derived(game?.title ?? 'game');
  let options = $derived(processorOptions(settings, game?.processor));
  let current = $derived(primaryOf(game?.actions ?? [])?.executable ?? null);
  let plan = $derived(
    buildApplyPlan({
      actions: game?.actions ?? [], savePaths: game?.savePaths ?? [], exe, actionName: name,
      argsText: args, suggestions, picked, processor: options.configured ? processor : null,
      currentProcessor: game?.processor, tools: options.tools,
    }),
  );
  let nothing = $derived(plan.summary.length === 1 && plan.summary[0] === 'Nothing to change');
  let busy = $derived(phase === 'detecting' || phase === 'applying' || phase === 'loading');

  onMount(() => {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    dialog?.showModal();
    void start();
  });
  onDestroy(() => opener?.focus());

  const message = (caught: unknown): string => {
    const failed = toEngineError(caught);
    return `${failed.message} (${failed.code})`;
  };

  async function start(): Promise<void> {
    try {
      game = await api.getGame(id);
      if (!game) throw { code: 'game.notFound', message: 'No such game.' };
      if (game.installDir === null) phase = 'folder';
      else await detect();
    } catch (caught) {
      error = message(caught);
      phase = 'review';
    }
  }

  async function browse(): Promise<void> {
    error = null;
    try {
      const folder = await api.pickFolder();
      if (!folder) return;
      await api.setInstallDir(id, folder);
      await library.refresh(id);
      game = await api.getGame(id);
      await detect();
    } catch (caught) {
      error = message(caught);
    }
  }

  async function scan(dir: string | null): Promise<CompatProbe | null> {
    try {
      return await api.rescanGame(id);
    } catch (first) {
      probeProblem = message(first);
      if (!dir) return null;
    }
    try {
      const found = await api.probeFolder(dir);
      probeProblem = null;
      return found;
    } catch (second) {
      probeProblem = message(second);
      return null;
    }
  }

  async function detect(): Promise<void> {
    phase = 'detecting';
    probeProblem = suggestProblem = null;
    const [found, suggested, tools] = await Promise.all([
      scan(game?.installDir ?? null),
      api.suggestSavePaths(id).catch((caught: unknown) => {
        suggestProblem = message(caught);
        return null;
      }),
      api.processorSettings().catch(() => null),
    ]);
    probe = found;
    suggestions = suggested;
    settings = tools;
    exe = defaultExeChoice(found, game?.actions ?? []);
    picked = suggestionRows(suggested).filter((row) => row.defaultOn).map((row) => row.index);
    const initial = processorOptions(tools, game?.processor);
    processor = { enabled: initial.enabled, toolId: initial.toolId };
    phase = 'review';
  }

  function close(applied: boolean): void {
    if (finished) return;
    finished = true;
    setupFlow.finish(applied || wrote);
  }

  function skip(): void {
    const needs = library.find(id)?.setup === 'needsSetup';
    if (needs) setupFlow.manual();
    else close(false);
  }

  async function apply(): Promise<void> {
    phase = 'applying';
    error = null;
    const done: string[] = [];
    // Plain data: the plan is built from reactive state, which cannot be cloned or sent as is.
    const step = $state.snapshot(plan);
    try {
      if (step.actions) await api.setGameActions(id, step.actions);
      if (step.actions) done.push('Play action');
      if (step.savePaths) await api.setGameSavePaths(id, step.savePaths);
      if (step.savePaths) done.push('save locations');
      if (step.processor) await api.setGameProcessor(id, step.processor);
    } catch (caught) {
      wrote ||= done.length > 0;
      error = `${message(caught)}${done.length ? ` Already applied: ${done.join(', ')}.` : ''}`;
      game = (await api.getGame(id).catch(() => null)) ?? game;
      await library.refresh(id);
      phase = 'review';
      return;
    }
    await library.refresh(id);
    activity.add('info', 'library', `${title}: auto-detect applied`);
    toasts.push(`${title}: auto-detect applied`);
    close(true);
  }
</script>

<dialog
  bind:this={dialog}
  aria-label="{reason === 'setup' ? 'Set up' : 'Detected for'} {title}"
  oncancel={(event) => {
    if (phase === 'applying') event.preventDefault();
  }}
  onclose={() => close(false)}
>
  <h2>{reason === 'setup' ? 'Set up' : 'Detected for'} {title}</h2>
  <p class="muted">Nothing is changed until you click Apply.</p>
  {#if phase === 'folder'}
    <p>Choose the game folder so its files can be checked.</p>
    <div><Button onclick={() => void browse()}>Browse…</Button></div>
  {:else if phase === 'loading' || phase === 'detecting'}
    <p class="muted" role="status">
      {phase === 'loading' ? 'Loading…' : 'Detecting programs, save locations and compatibility…'}
    </p>
  {:else}
    <div class="sections">
      <ExeChoice
        candidates={rankCandidates(probe)} installDir={game?.installDir ?? null} {current}
        problem={probeProblem} bind:choice={exe} bind:name bind:args
      />
      <SaveSuggestionList {suggestions} problem={suggestProblem} bind:picked />
      <CompatSummary {probe} />
      <ProcessorChoice {options} status={game?.processor?.status ?? null} bind:choice={processor} />
    </div>
    <div class="change">
      <strong>Will change</strong>
      <ul>
        {#each plan.summary as line (line)}<li>{line}</li>{/each}
      </ul>
    </div>
  {/if}
  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}
  <div class="actions">
    <Button variant="ghost" disabled={phase === 'applying'} onclick={skip}>Skip auto-detect</Button>
    <Button variant="ghost" disabled={phase === 'applying'} onclick={() => dialog?.close()}>
      Cancel
    </Button>
    <Button variant="primary" disabled={busy || phase === 'folder' || nothing} onclick={() => void apply()}>
      {phase === 'applying' ? 'Applying…' : 'Apply'}
    </Button>
  </div>
</dialog>

<style>
  dialog {
    width: min(42rem, 100vw - 2rem);
    max-height: calc(100vh - 2rem);
    margin: auto;
    padding: 1.25rem;
    overflow-y: auto;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  dialog > :global(*) {
    margin-top: 0.75rem;
  }

  h2 {
    margin-top: 0;
  }

  .sections {
    display: grid;
    gap: 0.75rem;
  }

  .change {
    padding: 0.625rem 0.75rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
  }

  .change ul {
    margin: 0.25rem 0 0;
    padding-left: 1.25rem;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
  }
</style>
