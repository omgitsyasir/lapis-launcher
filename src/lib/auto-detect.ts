// The rules behind the auto-detect review: what to pick by default and what Apply changes.
// Pure (no api, no Svelte), so node --test can load it.

import { sameSources } from './achievement-source-logic.ts';
import type { AchievementSource } from './achievement-types';
import { sameConfigPaths } from './config-path-logic.ts';
import type { ConfigPathRule } from './config-path-types';
import type { ExeCandidate, CompatProbe, SaveSuggestions, SuggestedRule } from './compat-types';
import type { LaunchAction, SavePathRule } from './edit-types';
import { parseArgs } from './launch-args.ts';
import { tooWideRule } from './wide-rule.ts';
import type { GameProcessor, GameProcessorConfig, ProcessorSettings } from './processor-types';

export type ExeChoice =
  | { kind: 'candidate'; path: string }
  | { kind: 'other'; path: string }
  | { kind: 'keep' };

export interface SuggestionRow {
  index: number;
  label: string;
  kind: SuggestedRule['kind'];
  os: SuggestedRule['os'];
  exists: boolean;
  selectable: boolean;
  defaultOn: boolean;
  reason: string | null;
  provider: 'pcgamingwiki' | 'ludusavi';
}

const flat = (path: string): string => path.replace(/\\/g, '/').toLowerCase();
const sameList = (a: string[], b: string[]): boolean =>
  a.length === b.length && a.every((item, i) => item === b[i]);

/** Best first; ties by path so the order never jumps. */
export function rankCandidates(probe: CompatProbe | null): ExeCandidate[] {
  if (!probe) return [];
  return [...probe.exeCandidates].sort(
    (a, b) => b.score - a.score || (a.path < b.path ? -1 : a.path > b.path ? 1 : 0),
  );
}

export const primaryOf = (actions: LaunchAction[]): LaunchAction | undefined =>
  actions.find((action) => action.isPrimary && action.executable);

export function defaultExeChoice(probe: CompatProbe | null, actions: LaunchAction[]): ExeChoice | null {
  if (primaryOf(actions)) return { kind: 'keep' };
  const top = rankCandidates(probe)[0];
  return top ? { kind: 'candidate', path: top.path } : null;
}

export function suggestionRows(suggestions: SaveSuggestions | null): SuggestionRow[] {
  return (suggestions?.rules ?? []).map((rule, index) => {
    const full = rule.skipped === null ? toSaveRule(rule) : null;
    // A local hint only: core refuses a rule like this with `rules.tooWide` when it is sent.
    const wide = full !== null && tooWideRule(full);
    // So it starts unticked but stays selectable: core, not this copy, has the last word.
    const selectable = rule.rule !== null && rule.skipped === null;
    return {
      index,
      label: rule.resolvedPath ?? rule.template,
      kind: rule.kind,
      os: rule.os,
      exists: rule.exists,
      selectable,
      defaultOn: selectable && rule.exists && !wide,
      reason: wide && full
        ? `Hint: ${full.path} looks too wide (core may refuse it as rules.tooWide)`
        : rule.skipped,
      provider: rule.provider ?? 'pcgamingwiki',
    };
  });
}

/** A full save rule from a suggestion's partial one, or `null` when it has no path. */
export function toSaveRule(suggested: SuggestedRule): SavePathRule | null {
  const rule = suggested.rule;
  if (!rule?.path) return null;
  return {
    path: rule.path,
    kind: rule.kind ?? 'File',
    os: rule.os ?? [suggested.os],
    workingDir: rule.workingDir ?? null,
    isRegex: rule.isRegex ?? false,
    include: rule.include ?? [],
    recursive: rule.recursive ?? true,
    store: rule.store ?? null,
  };
}

export interface ProcessorOptions {
  configured: boolean;
  tools: { id: string; name: string }[];
  enabled: boolean;
  toolId: string | null;
}

export function processorOptions(
  settings: ProcessorSettings | null,
  current: GameProcessor | undefined,
): ProcessorOptions {
  const tools = (settings?.tools ?? []).map((tool) => ({ id: tool.id, name: tool.name }));
  const configured = tools.length > 0;
  const kept = tools.find((tool) => tool.id === current?.toolId);
  return {
    configured,
    tools,
    enabled: configured && (current?.enabled ?? false),
    toolId: kept?.id ?? tools[0]?.id ?? null,
  };
}

export interface ApplyInput {
  actions: LaunchAction[];
  savePaths: SavePathRule[];
  exe: ExeChoice | null;
  actionName: string;
  argsText: string;
  suggestions: SaveSuggestions | null;
  picked: number[];
  processor: { enabled: boolean; toolId: string | null } | null;
  currentProcessor: GameProcessor | undefined;
  /** For the summary line only. */
  tools?: { id: string; name: string }[];
  /** The achievement sources the draft holds, and what the game has now. */
  achievementSources?: AchievementSource[];
  currentAchievementSources?: AchievementSource[];
  /** The config path rules the draft holds, and what the game has now. */
  configPaths?: ConfigPathRule[];
  currentConfigPaths?: ConfigPathRule[];
}

export interface ApplyPlan {
  actions: LaunchAction[] | null;
  savePaths: SavePathRule[] | null;
  processor: GameProcessorConfig | null;
  /** The rules to store; null when unchanged or not given. */
  achievementSources: AchievementSource[] | null;
  configPaths: ConfigPathRule[] | null;
  summary: string[];
}

function planActions(input: ApplyInput): LaunchAction[] | null {
  const { exe } = input;
  if (!exe || exe.kind === 'keep') return null;
  const args = parseArgs(input.argsText);
  const primary = primaryOf(input.actions);
  if (primary && flat(primary.executable ?? '') === flat(exe.path) && sameList(primary.arguments ?? [], args)) {
    return null;
  }
  const rest = input.actions
    .filter((action) => flat(action.executable ?? '') !== flat(exe.path))
    .map((action) => ({ ...action, isPrimary: false }));
  const added: LaunchAction = {
    name: input.actionName.trim() || 'Play',
    executable: exe.path,
    arguments: args,
    workingDir: null,
    isPrimary: true,
    os: [],
    arch: null,
    kind: 'game',
  };
  return [...rest, added];
}

function planSavePaths(input: ApplyInput): SavePathRule[] | null {
  const known = new Set(input.savePaths.map((rule) => `${rule.kind}|${flat(rule.path)}`));
  const added: SavePathRule[] = [];
  for (const index of input.picked) {
    const suggested = input.suggestions?.rules[index];
    if (!suggested || suggested.rule === null || suggested.skipped !== null) continue;
    const rule = toSaveRule(suggested);
    if (!rule) continue;
    const key = `${rule.kind}|${flat(rule.path)}`;
    if (known.has(key)) continue;
    known.add(key);
    added.push(rule);
  }
  return added.length ? [...input.savePaths, ...added] : null;
}

function planProcessor(input: ApplyInput): GameProcessorConfig | null {
  const choice = input.processor;
  if (!choice || (choice.enabled && choice.toolId === null)) return null;
  const now = input.currentProcessor;
  const nowEnabled = now?.enabled ?? false;
  if (choice.enabled === nowEnabled && (!choice.enabled || choice.toolId === (now?.toolId ?? null))) {
    return null;
  }
  return {
    enabled: choice.enabled,
    toolId: choice.enabled ? choice.toolId : (now?.toolId ?? null),
    exe: now?.exe ?? null,
  };
}

export function buildApplyPlan(input: ApplyInput): ApplyPlan {
  const actions = planActions(input);
  const savePaths = planSavePaths(input);
  const processor = planProcessor(input);
  const given = input.achievementSources;
  const achievementSources =
    given && !sameSources(given, input.currentAchievementSources ?? []) ? given : null;
  const wanted = input.configPaths;
  const configPaths = wanted && !sameConfigPaths(wanted, input.currentConfigPaths ?? []) ? wanted : null;
  const summary: string[] = [];
  if (actions && input.exe && input.exe.kind !== 'keep') summary.push(`Play action: ${input.exe.path}`);
  if (savePaths) {
    const count = savePaths.length - input.savePaths.length;
    summary.push(`Add ${count} save ${count === 1 ? 'location' : 'locations'}`);
  }
  if (processor) {
    const name = input.tools?.find((tool) => tool.id === processor.toolId)?.name ?? processor.toolId;
    summary.push(`Executable Processor: ${processor.enabled ? `on (${name})` : 'off'}`);
  }
  if (achievementSources) summary.push(`Achievement sources: ${achievementSources.length}`);
  if (configPaths) summary.push(`Config paths: ${configPaths.length}`);
  return {
    actions, savePaths, processor, achievementSources, configPaths,
    summary: summary.length ? summary : ['Nothing to change'],
  };
}
