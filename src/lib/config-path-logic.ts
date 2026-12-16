// Pure rules for config paths: the checks the engine makes (so the mock and the editor agree
// with it). Mirrors lapis-engine's config_rules.rs.

import { patternProblem, tooWide } from './achievement-source-logic.ts';
import type { ConfigPathRule } from './config-path-types';

export const MAX_CONFIG_PATHS = 32;

export interface ConfigPathProblem {
  code: 'rules.invalidPattern' | 'rules.tooWide';
  message: string;
}

const wild = (segment: string) => /[*?]/.test(segment);

/** Whether a folder segment (any before the file name) holds a wildcard. */
export function wildFolder(path: string): boolean {
  return path.split(/[/\\]/).slice(0, -1).some(wild);
}

/** The first problem the engine would report for these rules, in its order. */
export function configPathProblem(rules: ConfigPathRule[]): ConfigPathProblem | null {
  if (rules.length > MAX_CONFIG_PATHS) {
    return {
      code: 'rules.invalidPattern',
      message: `${rules.length} rules: a game has at most ${MAX_CONFIG_PATHS} config paths`,
    };
  }
  const seen = new Set<string>();
  for (const rule of rules) {
    const reason = patternProblem(rule.path, 'config');
    if (reason !== null) {
      return { code: 'rules.invalidPattern', message: `${rule.path}: ${reason}` };
    }
    if (rule.snapshot && wildFolder(rule.path)) {
      return {
        code: 'rules.invalidPattern',
        message: `${rule.path}: a snapshotted config path may have wildcards only in its file name`,
      };
    }
    if (tooWide(rule.path, { starNameIsFolder: true })) {
      return { code: 'rules.tooWide', message: `${rule.path} takes in too much of the disk` };
    }
    if (seen.has(rule.path)) {
      return { code: 'rules.invalidPattern', message: `${rule.path}: the same path is listed twice` };
    }
    seen.add(rule.path);
  }
  return null;
}

/** A new, empty rule. */
export function blankConfigPath(): ConfigPathRule {
  return { path: '', snapshot: false };
}

export function sameConfigPaths(a: ConfigPathRule[], b: ConfigPathRule[]): boolean {
  return a.length === b.length && a.every((rule, i) => rule.path === b[i].path && rule.snapshot === b[i].snapshot);
}
