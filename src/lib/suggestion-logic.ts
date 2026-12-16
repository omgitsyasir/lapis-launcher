// Pure logic of the rule suggestion lists (Edit Game 'Suggestions…' dialog and the wizard's
// achievement and config steps): what each suggestion adds, whether a draft holds it already.

import type { AchievementSource } from './achievement-types';
import type { CompatProbe } from './compat-types';
import type { ConfigPathRule } from './config-path-types';
import type { SavePathRule } from './edit-types';
import type { RuleSuggestions, SuggestedSaveRule } from './suggestion-types';

export type SuggestionPick =
  | { kind: 'save'; rule: SavePathRule }
  | { kind: 'achievement'; rule: AchievementSource }
  | { kind: 'config'; rule: ConfigPathRule };

export interface PickRow {
  kind: SuggestionPick['kind'];
  label: string;
  reason: string;
  pick: SuggestionPick;
}

/** The rules a draft holds; the dialog and the wizard steps pass what they have. */
export interface RuleDraft {
  savePaths?: SavePathRule[];
  achievementSources?: AchievementSource[];
  configPaths?: ConfigPathRule[];
}

/** A full save rule from the partial one core serialises. */
export function fillSaveRule(rule: SuggestedSaveRule): SavePathRule {
  return {
    path: rule.path ?? '',
    kind: rule.kind ?? 'File',
    os: rule.os ?? [],
    workingDir: rule.workingDir ?? null,
    isRegex: rule.isRegex ?? false,
    include: rule.include ?? [],
    recursive: rule.recursive ?? true,
    store: rule.store ?? null,
  };
}

/** Every suggestion as a row, grouped save, config, achievement. */
export function picksOf(suggestions: RuleSuggestions): PickRow[] {
  return [
    ...suggestions.savePaths.map(({ rule, reason }): PickRow => {
      const full = fillSaveRule(rule);
      return { kind: 'save', label: full.path, reason, pick: { kind: 'save', rule: full } };
    }),
    ...suggestions.configPaths.map(({ rule, reason }): PickRow => ({
      kind: 'config', label: rule.path, reason, pick: { kind: 'config', rule },
    })),
    ...suggestions.achievementSources.map(({ rule, reason }): PickRow => ({
      kind: 'achievement', label: rule.path, reason, pick: { kind: 'achievement', rule },
    })),
  ];
}

const sameInclude = (a: string[], b: string[]) => a.length === b.length && a.every((x, i) => x === b[i]);

/** Whether the draft already holds this rule (a save rule by path, kind and include; a source
 *  by path and format; a config path by path). */
export function inDraft(draft: RuleDraft, pick: SuggestionPick): boolean {
  switch (pick.kind) {
    case 'save':
      return (draft.savePaths ?? []).some((held) =>
        held.path === pick.rule.path && held.kind === pick.rule.kind && sameInclude(held.include, pick.rule.include));
    case 'achievement':
      return (draft.achievementSources ?? []).some((held) =>
        held.path === pick.rule.path && held.format === pick.rule.format);
    case 'config':
      return (draft.configPaths ?? []).some((held) => held.path === pick.rule.path);
  }
}

/** A plain copy of a rule. Rules are JSON, and the pick may be a Svelte state proxy, which
 *  structuredClone refuses (DataCloneError). */
const copy = <T>(rule: T): T => JSON.parse(JSON.stringify(rule)) as T;

/** Adds the rule to the draft unless it is there; true when it was added. */
export function addPick(draft: RuleDraft, pick: SuggestionPick): boolean {
  if (inDraft(draft, pick)) return false;
  switch (pick.kind) {
    case 'save': (draft.savePaths ??= []).push(copy(pick.rule)); break;
    case 'achievement': (draft.achievementSources ??= []).push(copy(pick.rule)); break;
    case 'config': (draft.configPaths ??= []).push(copy(pick.rule)); break;
  }
  return true;
}

/** A line for the sources that could not be reached, or null. */
export function warningText(codes: string[]): string | null {
  return codes.length ? `Some sources could not be reached: ${codes.join(', ')}` : null;
}

export interface StepSuggestions {
  achievementSources: RuleSuggestions['achievementSources'];
  configPaths: RuleSuggestions['configPaths'];
  warnings: string[];
  /** True when `suggestRules` failed and the folder probe's lists are shown instead. */
  fromProbe: boolean;
}

/** What the wizard's achievement and config steps list. They run after the game exists and its
 *  metadata was refreshed, so `suggestRules` (describe hints included) is asked; the probe ran
 *  before any metadata and is only the fallback when that fails. */
export async function stepSuggestions(
  fetchRules: () => Promise<RuleSuggestions>,
  probe: Pick<CompatProbe, 'suggestedAchievementSources' | 'suggestedConfigPaths' | 'suggestionWarnings'> | null,
): Promise<StepSuggestions> {
  try {
    const found = await fetchRules();
    return {
      achievementSources: found.achievementSources, configPaths: found.configPaths,
      warnings: found.warnings, fromProbe: false,
    };
  } catch {
    return {
      achievementSources: probe?.suggestedAchievementSources ?? [],
      configPaths: probe?.suggestedConfigPaths ?? [],
      warnings: probe?.suggestionWarnings ?? [],
      fromProbe: true,
    };
  }
}
