// Which steps the add / set-up wizard shows and when each lets you go on. Pure (no api, no
// Svelte), so node --test can load it. The rules for the choices themselves live in
// auto-detect.ts, setup-logic.ts and metadata-match.ts.

import type { ExeChoice } from './auto-detect.ts';
import type { EngineFeatures } from './compat-types';
import { parseArgs } from './launch-args.ts';

export type StepId =
  | 'folder' | 'detect' | 'play' | 'match' | 'add' | 'saves' | 'achievements' | 'configs' | 'review';
export type WizardMode = 'add' | 'existing';

export const STEP_LABELS: Record<StepId, string> = {
  folder: 'Folder',
  detect: 'Detect',
  play: 'Play action',
  match: 'Match',
  add: 'Add',
  saves: 'Save locations',
  achievements: 'Achievement sources',
  configs: 'Config files',
  review: 'Review',
};

/** What the engine can do until it has said otherwise. */
export const NO_FEATURES: EngineFeatures = { achievementSources: false, configPaths: false };

export interface StepContext {
  hasInstallDir: boolean;
  features: EngineFeatures;
}

/** What `canAdvance` looks at. */
export interface StepDraft {
  installDir: string;
  title: string;
  exe: ExeChoice | null;
  args: string;
}

export type Advance = { ok: true } | { ok: false; reason: string };

export function visibleSteps(mode: WizardMode, ctx: StepContext): StepId[] {
  const steps: StepId[] = [];
  const existing = mode === 'existing';
  if (!(existing && ctx.hasInstallDir)) steps.push('folder');
  steps.push('detect', 'play');
  if (!existing) steps.push('match', 'add');
  steps.push('saves');
  if (ctx.features.achievementSources) steps.push('achievements');
  if (ctx.features.configPaths) steps.push('configs');
  steps.push('review');
  return steps;
}

/** An unclosed quote swallows the rest of the text, so a trailing sentinel never splits off. */
export function argsProblem(text: string): string | null {
  const plain = parseArgs(text);
  const probe = parseArgs(`${text} x`);
  const closed = probe.length === plain.length + 1 && probe[probe.length - 1] === 'x';
  return closed ? null : 'Arguments have an unclosed quote.';
}

export function canAdvance(step: StepId, draft: StepDraft): Advance {
  if (step === 'folder') {
    if (!draft.installDir.trim()) return { ok: false, reason: 'Choose the game folder.' };
    if (!draft.title.trim()) return { ok: false, reason: 'Enter a title.' };
  }
  if (step === 'play') {
    if (!draft.exe) return { ok: false, reason: 'Pick the program that starts the game.' };
    const problem = draft.exe.kind === 'keep' ? null : argsProblem(draft.args);
    if (problem) return { ok: false, reason: problem };
  }
  return { ok: true };
}

/** True once the Add step has run: the game exists, so Back stops there. */
export function isPastCommit(steps: StepId[], current: StepId): boolean {
  const commit = steps.indexOf('add');
  return commit >= 0 && steps.indexOf(current) > commit;
}

export function nextStep(steps: StepId[], current: StepId): StepId | undefined {
  return steps[steps.indexOf(current) + 1];
}

/** The step before, or `undefined` at the start or when it would cross the commit point. */
export function prevStep(steps: StepId[], current: StepId): StepId | undefined {
  const index = steps.indexOf(current);
  const before = index > 0 ? steps[index - 1] : undefined;
  if (before === undefined) return undefined;
  return isPastCommit(steps, current) && steps.indexOf(before) <= steps.indexOf('add') ? undefined : before;
}
