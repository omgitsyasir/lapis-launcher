// Pure rules for achievement sources: the checks the engine makes (so the mock and the editor
// agree with it) and the small helpers the editor uses. Mirrors lapis-engine's
// achievement_rules.rs and refresh_wide.rs.

import type { AchievementFormat, AchievementSource } from './achievement-types';

export const MAX_SOURCES = 32;
const MAX_PATTERN_CHARS = 1024;

export interface SourceProblem {
  code: 'achievements.unknownFormat' | 'rules.invalidPattern' | 'rules.tooWide';
  message: string;
}

/** Folders that hold far more than one game's saves, below whatever anchors a path. */
const TOO_WIDE = new Set([
  '', 'appdata', 'appdata/roaming', 'appdata/local', 'appdata/locallow', 'documents',
  'documents/my games', 'saved games', 'desktop', 'downloads', 'pictures', 'videos', 'music',
  'movies', '.config', '.local', '.local/share',
]);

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

function shortName(segment: string): boolean {
  const stem = segment.replace(/[. ]+$/, '').split('.')[0];
  const at = stem.lastIndexOf('~');
  return at > 0 && /^\d+$/.test(stem.slice(at + 1)) && [...stem].length <= 8;
}

/** Whether the pattern reads a folder that holds far more than one game's files. With
 *  `starNameIsFolder` a file name made only of `*` counts as the whole folder (config paths). */
export function tooWide(path: string, { starNameIsFolder = false } = {}): boolean {
  const segments = parts(path);
  const last = segments.length - 1;
  const firstWild = segments.findIndex(wild);
  const folderEnd = firstWild >= 0 && firstWild < last ? firstWild : last;
  const hasInclude = !(firstWild >= 0 && firstWild < last) && !(starNameIsFolder && /^\*+$/.test(segments[last]));
  const folder = segments.slice(0, folderEnd).join('/');
  if (parts(folder).some(shortName)) return true;
  let below: string;
  let install = false;
  if (folder.toLowerCase().startsWith('{installdir}')) {
    below = folder.slice('{InstallDir}'.length);
    install = true;
  } else if (folder.startsWith('%') && folder.indexOf('%', 1) > 0) {
    below = folder.slice(folder.indexOf('%', 1) + 1);
  } else if (/^[~$]/.test(folder)) {
    const cut = folder.search(/[/\\]/);
    below = cut < 0 ? '' : folder.slice(cut);
  } else {
    below = folder;
    install = true;
  }
  const names = below.split(/[/\\]/).map((s) => s.replace(/[. ]+$/, '').toLowerCase()).filter(Boolean);
  if (!install && names.length > 0 && (names[0] === 'onedrive' || names[0].startsWith('onedrive - '))) {
    names.shift();
  }
  const joined = names.join('/');
  if (install && joined === '') return !hasInclude;
  return TOO_WIDE.has(joined);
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
