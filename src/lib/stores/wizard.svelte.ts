import { api } from '../api';
import {
  buildApplyPlan, defaultExeChoice, processorOptions, suggestionRows, type ApplyPlan,
  type ExeChoice, type ProcessorOptions,
} from '../auto-detect';
import type { AchievementSource } from '../achievement-types';
import type { CompatProbe, EngineFeatures, SaveSuggestions } from '../compat-types';
import type { ConfigPathRule } from '../config-path-types';
import { pickBlock } from '../metadata-match';
import type { ProcessorSettings } from '../processor-types';
import type { Candidate } from '../search-types';
import { parseStoreId } from '../setup-logic';
import type { GameEntity } from '../types';
import {
  canAdvance, NO_FEATURES, nextStep, prevStep, visibleSteps, type Advance, type StepId,
  type WizardMode,
} from '../wizard-steps';
import { activity } from './activity.svelte';
import { isGame, libraryEdit } from './library-edit.svelte';
import { library } from './library.svelte';
import { setupFlow, type SetupReason } from './setup-flow.svelte';
import { toasts } from './toasts.svelte';
import { loadSuggestions, message, scanFolder, writePlan } from './wizard-io';
import { ui } from './ui.svelte';

type Busy = 'loading' | 'detecting' | 'searching' | 'adding' | 'applying';

/** One run of the add / set-up wizard: its draft, the api calls behind each step, and Apply. */
export class Wizard {
  readonly mode: WizardMode;
  gameId = $state<string | null>(null);
  game = $state<GameEntity | null>(null);
  step = $state<StepId>('folder');
  features = $state<EngineFeatures>(NO_FEATURES);
  busy = $state<Busy | null>('loading');
  error = $state<string | null>(null);

  installDir = $state('');
  title = $state('');
  canonicalId = $state('');
  idProblem = $state<string | null>(null);
  exe = $state<ExeChoice | null>(null);
  name = $state('Play');
  args = $state('');
  picked = $state<number[]>([]);
  processor = $state<{ enabled: boolean; toolId: string | null }>({ enabled: false, toolId: null });
  achievementSources = $state<AchievementSource[]>([]);
  configPaths = $state<ConfigPathRule[]>([]);

  probe = $state<CompatProbe | null>(null);
  probeProblem = $state<string | null>(null);
  suggestions = $state<SaveSuggestions | null>(null);
  suggestProblem = $state<string | null>(null);
  settings = $state<ProcessorSettings | null>(null);
  results = $state<Candidate[] | null>(null);
  searched = $state('');
  searchProblem = $state<string | null>(null);

  /** The game already had a folder when the wizard opened, so Folder is not a step. */
  hadDir = $state(false);
  #closed = false;
  /** Something was written before an Apply failed: the flow still counts as applied. */
  #wrote = false;

  constructor(readonly reason: SetupReason, id: string | null) {
    this.mode = reason === 'add' ? 'add' : 'existing';
    this.gameId = id;
  }

  // Getters, not $derived fields: `mode` and `reason` are set in the constructor.
  get steps(): StepId[] {
    return visibleSteps(this.mode, { hasInstallDir: this.hadDir, features: this.features });
  }

  get options(): ProcessorOptions {
    return processorOptions(this.settings, this.game?.processor);
  }

  get plan(): ApplyPlan {
    return buildApplyPlan({
      actions: this.game?.actions ?? [], savePaths: this.game?.savePaths ?? [], exe: this.exe,
      actionName: this.name, argsText: this.args, suggestions: this.suggestions,
      picked: this.picked, processor: this.options.configured ? this.processor : null,
      currentProcessor: this.game?.processor, tools: this.options.tools,
      achievementSources: $state.snapshot(this.achievementSources),
      currentAchievementSources: this.game?.achievementSources ?? [],
      configPaths: $state.snapshot(this.configPaths),
      currentConfigPaths: this.game?.configPaths ?? [],
    });
  }

  get advance(): Advance {
    return canAdvance(this.step, {
      installDir: this.installDir, title: this.title, exe: this.exe, args: this.args,
    });
  }

  get canBack(): boolean {
    return this.busy === null && prevStep(this.steps, this.step) !== undefined;
  }

  get heading(): string {
    if (this.mode === 'add') return 'Add a game';
    return `${this.reason === 'setup' ? 'Set up' : 'Detected for'} ${this.title || 'game'}`;
  }

  blockOf = (candidate: Candidate): string | null => pickBlock(candidate, this.gameId ?? '');

  async open(): Promise<void> {
    try {
      this.features = await api.engineFeatures().catch(() => NO_FEATURES);
      if (this.gameId) {
        this.game = await api.getGame(this.gameId);
        if (!this.game) throw { code: 'game.notFound', message: 'No such game.' };
        this.title = this.game.title;
        this.installDir = this.game.installDir ?? '';
        this.achievementSources = structuredClone(this.game.achievementSources ?? []);
        this.configPaths = structuredClone(this.game.configPaths ?? []);
        this.hadDir = this.game.installDir !== null;
      }
      this.step = this.steps[0] ?? 'detect';
      this.busy = null;
      if (this.step === 'detect') await this.#detect();
    } catch (caught) {
      this.error = message(caught);
      this.busy = null;
    }
  }

  async browse(): Promise<void> {
    this.error = null;
    try {
      const folder = await api.pickFolder();
      if (!folder) return;
      this.installDir = folder;
      if (this.mode === 'add' && !this.title.trim()) {
        this.title = folder.split(/[/\\]/).filter(Boolean).pop() ?? '';
      }
    } catch (caught) {
      this.error = message(caught);
    }
  }

  async next(): Promise<void> {
    if (this.busy || !this.advance.ok) return;
    this.error = null;
    if (this.step === 'folder') await this.#acceptFolder();
    else if (this.step === 'add') await this.#add();
    else if (this.step === 'review') await this.#apply();
    else this.#go(nextStep(this.steps, this.step));
    if (this.step === 'match' && this.searched !== this.title.trim()) void this.search();
  }

  back(): void {
    if (this.busy) return;
    this.error = null;
    this.#go(prevStep(this.steps, this.step));
  }

  cancel(): void {
    this.#close(false);
  }

  /** Falls back to the manual dialog; only for a game that already exists. */
  skip(): void {
    if (library.find(this.gameId ?? '')?.setup === 'needsSetup') setupFlow.manual();
    else this.#close(false);
  }

  setId(text: string): void {
    const parsed = text.trim() ? parseStoreId(text) : null;
    this.idProblem = parsed && !parsed.ok ? parsed.message : null;
    this.canonicalId = parsed?.ok ? parsed.id : '';
  }

  async search(): Promise<void> {
    const query = this.title.trim();
    if (!query || this.busy) return;
    this.busy = 'searching';
    this.searchProblem = null;
    this.searched = query;
    try {
      this.results = (await api.searchGames(query, 10)).candidates;
    } catch (caught) {
      this.results = null;
      this.searchProblem = message(caught);
    } finally {
      this.busy = null;
    }
  }

  pick(candidate: Candidate | null): void {
    this.canonicalId = candidate && this.blockOf(candidate) === null ? candidate.canonicalId : '';
    this.idProblem = null;
  }

  #go(step: StepId | undefined): void {
    if (step) this.step = step;
  }

  async #acceptFolder(): Promise<void> {
    if (this.mode === 'existing' && this.gameId && this.game?.installDir !== this.installDir.trim()) {
      try {
        await api.setInstallDir(this.gameId, this.installDir.trim());
        await library.refresh(this.gameId);
        this.game = await api.getGame(this.gameId);
      } catch (caught) {
        this.error = message(caught);
        return;
      }
    }
    this.step = 'detect';
    await this.#detect();
  }

  async #scan(): Promise<CompatProbe | null> {
    const { probe, problem } = await scanFolder(this.gameId, this.installDir.trim());
    this.probeProblem = problem;
    return probe;
  }

  async #loadSuggestions(id: string): Promise<void> {
    const { suggestions, problem } = await loadSuggestions(id);
    this.suggestions = suggestions;
    this.suggestProblem = problem;
    this.picked = suggestionRows(suggestions).filter((row) => row.defaultOn).map((row) => row.index);
  }

  async #detect(): Promise<void> {
    this.busy = 'detecting';
    const id = this.gameId;
    const [found, tools] = await Promise.all([
      this.#scan(),
      api.processorSettings().catch(() => null),
      id ? this.#loadSuggestions(id) : Promise.resolve(),
    ]);
    this.probe = found;
    this.settings = tools;
    this.exe = defaultExeChoice(found, this.game?.actions ?? []);
    const initial = processorOptions(tools, this.game?.processor);
    this.processor = { enabled: initial.enabled, toolId: initial.toolId };
    this.busy = null;
  }

  async #add(): Promise<void> {
    this.busy = 'adding';
    const result = await libraryEdit.addGame({
      title: this.title.trim(), installDir: this.installDir.trim(), canonicalId: this.canonicalId,
    });
    if (!isGame(result)) {
      this.error = `${result.message} (${result.code})`;
      this.busy = null;
      return;
    }
    this.gameId = result.id;
    this.game = result;
    this.achievementSources = structuredClone(result.achievementSources ?? []);
    this.configPaths = structuredClone(result.configPaths ?? []);
    setupFlow.adopt(result.id);
    await this.#loadSuggestions(result.id);
    this.busy = null;
    this.#go(nextStep(this.steps, 'add'));
  }

  async #apply(): Promise<void> {
    const id = this.gameId;
    if (!id) return;
    this.busy = 'applying';
    // Plain data: the plan is built from reactive state, which cannot be cloned or sent as is.
    const { error, wrote } = await writePlan(id, $state.snapshot(this.plan));
    this.#wrote ||= wrote;
    if (error) {
      this.error = error;
      this.game = (await api.getGame(id).catch(() => null)) ?? this.game;
      await library.refresh(id);
      this.busy = null;
      return;
    }
    await library.refresh(id);
    const title = this.game?.title ?? this.title;
    const text = this.mode === 'add' ? `${title}: added and set up` : `${title}: auto-detect applied`;
    activity.add('info', 'library', text);
    toasts.push(text);
    this.busy = null;
    this.#close(true);
  }

  #close(applied: boolean): void {
    if (this.#closed) return;
    this.#closed = true;
    // A game made by the Add step stays after Cancel; show it.
    if (this.mode === 'add' && this.gameId) ui.go({ kind: 'game', id: this.gameId });
    setupFlow.finish(applied || this.#wrote);
  }

  /** The dialog was closed from outside (Escape, backdrop). */
  closed(): void {
    this.#close(false);
  }
}
