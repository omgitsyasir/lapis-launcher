// What the preview's "suggest rules" finds, by game. Deterministic: no clock, no randomness.
// Like core, a suggestion equal to a rule the game already holds is left out.

import type { AchievementSource } from '../achievement-types';
import type { ConfigPathRule } from '../config-path-types';
import type { SavePathRule } from '../edit-types';
import type { RuleSuggestion, RuleSuggestions, SuggestedSaveRule } from '../suggestion-types';
import type { GameEntity } from '../types';

/** This sample game's suggestion sources are unreachable, as is any game with `?features=suggestWarn`. */
export const WARNING_GAME = 'tidewake';

type Held = Pick<GameEntity, 'id' | 'title' | 'canonicalId' | 'savePaths' | 'achievementSources' | 'configPaths'>;

const SOURCE: RuleSuggestion<AchievementSource> = {
  rule: { path: '{InstallDir}/steam_settings/saves/*/achievements.json', format: 'gse' },
  reason: 'found steam_settings/ in the install folder',
};

const CONFIG: RuleSuggestion<ConfigPathRule> = {
  rule: { path: '{InstallDir}/cfg/settings.ini', snapshot: false },
  reason: 'config file next to the game executable',
};

/** What the store page's describe hints give a steam-linked game (stored on the game by core). */
function storeHint(title: string): RuleSuggestion<ConfigPathRule> {
  return {
    rule: { path: `%LOCALAPPDATA%/${title.replace(/\s+/g, '')}/settings.ini`, snapshot: false },
    reason: 'from the Steam store page',
  };
}

function saveRule(title: string): RuleSuggestion<SuggestedSaveRule> {
  return {
    rule: {
      path: `%APPDATA%/${title.replace(/\s+/g, '')}/saves`, kind: 'File', os: ['windows'],
      workingDir: null, isRegex: false, include: [], recursive: true, store: null,
    },
    reason: 'Ludusavi manifest',
  };
}

const sameSave = (a: SuggestedSaveRule, b: SavePathRule) =>
  a.path === b.path && (a.kind ?? 'File') === b.kind &&
  (a.include ?? []).join('|') === b.include.join('|');

export function wantsWarning(id: string, search?: string): boolean {
  const query = search ?? (typeof window === 'undefined' ? '' : window.location.search);
  const features = (new URLSearchParams(query).get('features') ?? '').split(',');
  return id === WARNING_GAME || features.includes('suggestWarn');
}

export function ruleSuggestionsFor(game: Held, search?: string): RuleSuggestions {
  const saves = game.canonicalId.startsWith('steam:') ? [saveRule(game.title)] : [];
  return structuredClone({
    savePaths: saves.filter((s) => !(game.savePaths ?? []).some((held) => sameSave(s.rule, held))),
    achievementSources: [SOURCE].filter(
      (s) => !(game.achievementSources ?? []).some((h) => h.path === s.rule.path && h.format === s.rule.format),
    ),
    configPaths: [...(game.canonicalId.startsWith('steam:') ? [storeHint(game.title)] : []), CONFIG].filter((s) => !(game.configPaths ?? []).some((h) => h.path === s.rule.path)),
    warnings: wantsWarning(game.id, search) ? ['wiki.unavailable'] : [],
  });
}

/** The probe's suggestion lists for a fixture (no held rules yet). */
export function probeSuggestions(title: string, steam: boolean) {
  return {
    suggestedSavePaths: steam ? [saveRule(title)] : [],
    suggestedAchievementSources: [structuredClone(SOURCE)],
    suggestedConfigPaths: [structuredClone(CONFIG)], // no store hints: the probe ran before any metadata
    suggestionWarnings: [] as string[],
  };
}
