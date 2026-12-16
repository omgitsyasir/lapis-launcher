// Pure rules for achievement sources: the checks the engine makes (so the mock and the editor
// agree with it) and the small helpers the editor uses. Mirrors lapis-engine's
// achievement_rules.rs and refresh_wide.rs.

import type { AchievementFormat, AchievementSource } from './achievement-types';
import { tooWideRule } from './wide-rule.ts';

export const MAX_SOURCES = 32;
const MAX_PATTERN_CHARS = 1024;

export interface SourceProblem {
  code: 'achievements.unknownFormat' | 'rules.invalidPattern' | 'rules.tooWide';
  message: string;
}

const parts = (path: string) => path.split(/[/\\]/);
const wild = (segment: string) => /[*?]/.test(segment);

function isAnchor(first: string): boolean {
  const drive = /^[A-Za-z]:$/.test(first);
  const percent = first.length > 2 && first.startsWith('%') && first.endsWith('%') &&
    first.split('%').length === 3;
  return first === '' || first === '~' || first === '{InstallDir}' || percent ||
    (first.length > 1 && first.startsWith('$')) || drive;
}

/** Why a pattern is not acceptable, or null. */
export function patternProblem(path: string, subject = 'achievement'): string | null {
  if (path.trim() === '') return 'it is blank';
  if ([...path].length > MAX_PATTERN_CHARS) return 'it is longer than 1024 characters';
  if (path.includes('\0')) return 'it holds a NUL character';
  if (path.includes('{Store')) return `store variables can't name ${subject} files`;
  const [first, ...rest] = parts(path);
  if (wild(first)) return 'its first segment has a wildcard';
  if (!isAnchor(first)) return "it doesn't start at {InstallDir}, a variable, ~, a drive or /";
  if (rest.length === 0 || rest[rest.length - 1] === '') return "it doesn't end in a file name";
  for (const segment of rest) {
    if (segment === '') return 'it has an empty segment';
    if (segment === '.' || segment === '..') return "it has a '.' or '..' segment";
    if (segment.includes('**')) return "'**' is not supported";
  }
  return null;
}

/** The folder a file pattern reads, as a rule: the fixed segments before the first wildcard
 *  segment that is not the last, with the file name as the include otherwise. Mirrors
 *  lapis-domain's pattern_folder_rule. */
export function patternFolderRule(path: string): { path: string; include: string[] } {
  const segments = parts(path);
  const last = segments.length - 1;
  const firstWild = segments.findIndex(wild);
  if (firstWild >= 0 && firstWild < last) return { path: segments.slice(0, firstWild).join('/'), include: [] };
  return { path: segments.slice(0, last).join('/'), include: [segments[last]] };
}

/** A local hint whether the pattern reads a folder that holds far more than one game's files
 *  (core's `rules.tooWide` is the answer). With `starNameIsFolder` a file name made only of
 *  `*` counts as the whole folder (config paths). */
export function tooWide(path: string, { starNameIsFolder = false } = {}): boolean {
  const rule = patternFolderRule(path);
  if (starNameIsFolder) rule.include = rule.include.filter((name) => !/^\*+$/.test(name));
  return tooWideRule(rule);
}

/** The first problem the engine would report for these rules, in its order. */
export function sourceProblem(
  rules: AchievementSource[], formatIds: string[],
): SourceProblem | null {
  if (rules.length > MAX_SOURCES) {
    return {
      code: 'rules.invalidPattern',
      message: `${rules.length} rules: a game has at most 32 achievement sources`,
    };
  }
  for (const rule of rules) {
    if (!formatIds.includes(rule.format)) {
      return { code: 'achievements.unknownFormat', message: `Unknown achievement format: ${rule.format}` };
    }
    const reason = patternProblem(rule.path);
    if (reason !== null) {
      return { code: 'rules.invalidPattern', message: `${rule.path}: ${reason}` };
    }
    if (tooWide(rule.path)) {
      return { code: 'rules.tooWide', message: `${rule.path} takes in too much of the disk` };
    }
  }
  return null;
}

/** A new, empty rule in the first format. */
export function blankSource(formats: AchievementFormat[]): AchievementSource {
  return { path: '', format: formats[0]?.id ?? '' };
}

export function formatName(formats: AchievementFormat[], id: string): string {
  return formats.find((format) => format.id === id)?.displayName ?? id;
}

export function sameSources(a: AchievementSource[], b: AchievementSource[]): boolean {
  return a.length === b.length && a.every((rule, i) => rule.path === b[i].path && rule.format === b[i].format);
}
