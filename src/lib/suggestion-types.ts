// Rule suggestions for one game (lapis-engine beta.8, docs/reference/commands/compat.md#suggest_rules).
// Each rule is in the shape its setter takes; `reason` says why it was suggested.

import type { AchievementSource } from './achievement-types';
import type { SuggestedRule } from './compat-types';
import type { ConfigPathRule } from './config-path-types';

/** A save rule as core serialises it: every field a rule has, but the type keeps them optional. */
export type SuggestedSaveRule = NonNullable<SuggestedRule['rule']>;

export interface RuleSuggestion<R> {
  rule: R;
  reason: string;
}

export interface RuleSuggestions {
  savePaths: RuleSuggestion<SuggestedSaveRule>[];
  achievementSources: RuleSuggestion<AchievementSource>[];
  configPaths: RuleSuggestion<ConfigPathRule>[];
  /** Error codes of the sources that could not answer (e.g. `wiki.unavailable`). */
  warnings: string[];
}
