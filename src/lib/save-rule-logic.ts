// The checks the engine makes on a save rule that is sent to it (check_save_paths, then
// too_wide), so the mock and the rule editor agree with it. The too-wide result of
// `ruleProblem` is a hint while typing: core's own `rules.tooWide` error is the answer.

import type { SavePathRule } from './edit-types';
import { tooWideRule } from './wide-rule.ts';

export interface SaveRuleProblem {
  code: 'library.invalidSavePath' | 'rules.tooWide';
  message: string;
}

const MAX_PATTERNS = 64;
const MAX_PATTERN_CHARS = 255;

function invalid(rule: SavePathRule): string | null {
  if (!rule.path.trim()) return 'Every rule needs a path.';
  if (rule.path.split(/[/\\]/).includes('..')) return `${rule.path}: it has a '..' segment.`;
  if (rule.store != null && !/^[A-Za-z0-9-]+$/.test(rule.store)) {
    return `${rule.path}: the store is not a platform name.`;
  }
  const bad = rule.include.length > MAX_PATTERNS || rule.include.some(
    (item) => !item || /[/\\]|\{Store/.test(item) || [...item].length > MAX_PATTERN_CHARS,
  );
  return bad ? 'Include patterns name files; they cannot contain / or \\.' : null;
}

/** The first problem core reports for these rules when they are sent: every rule through
 *  check_save_paths, then the first too-wide rule. */
export function savePathProblem(rules: SavePathRule[]): SaveRuleProblem | null {
  for (const rule of rules) {
    const message = invalid(rule);
    if (message !== null) return { code: 'library.invalidSavePath', message };
  }
  const wide = rules.find((rule) => tooWideRule(rule));
  return wide ? { code: 'rules.tooWide', message: `${wide.path} takes in too much of the disk` } : null;
}

/** The problem a single row would hit. */
export const ruleProblem = (rule: SavePathRule): SaveRuleProblem | null => savePathProblem([rule]);

/** What core answers when these rules are sent (set_save_paths), as an error; null when they
 *  pass. For a too-wide rule core names the path in quotes and says why. */
export function savePathRefusal(rules: SavePathRule[]): { code: string; message: string } | null {
  const problem = savePathProblem(rules);
  if (problem === null) return null;
  if (problem.code !== 'rules.tooWide') return problem;
  const wide = rules.find((rule) => tooWideRule(rule));
  return { code: problem.code, message: `'${wide?.path ?? ''}' takes in far more than one game's files` };
}

/** The path of the first too-wide rule: the one core's `rules.tooWide` refusal names. */
export const firstWidePath = (rules: SavePathRule[]): string | null =>
  rules.find((rule) => tooWideRule(rule))?.path ?? null;

/** The row core's refusal still belongs to: the first too-wide rule, only while its path is the
 *  one core refused. -1 once that row's path changed (or the row is gone), so a row never shows
 *  core's message for an earlier path. */
export function refusalRow(rules: SavePathRule[], refusedPath: string | null): number {
  if (refusedPath === null) return -1;
  const index = rules.findIndex((rule) => tooWideRule(rule));
  return index >= 0 && rules[index]?.path === refusedPath ? index : -1;
}
