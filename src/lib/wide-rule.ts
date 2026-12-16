// Whether a rule takes in far more than one game's files. Mirrors lapis-engine's
// too_wide at v0.1.0-beta.9, whose canonical list is protocol/v1/fixtures/rules/too-wide.json.
//
// This is only an instant hint while typing. Core's own `rules.tooWide` error is the answer:
// after Test or Save, show core's error (the live adapter returns it, the mock imitates it),
// never this check's result. scripts/tests/wide-rule-drift.test.ts runs this check over every
// case of that fixture in the core crate the app is built against, and compares the lists.

/** Folders that hold far more than one game's files, below whatever anchors a rule. */
export const TOO_WIDE_FOLDERS: readonly string[] = [
  '', 'appdata', 'appdata/roaming', 'appdata/local', 'appdata/locallow', 'documents',
  'documents/my games', 'saved games', 'desktop', 'downloads', 'pictures', 'videos', 'music',
  'movies', '.config', '.local', '.local/share', '.local/state', '.cache', 'public',
  'public/documents', 'programdata',
];

const TOO_WIDE = new Set(TOO_WIDE_FOLDERS);

/** Windows anchors (compared without case) and the folder below the profile they stand for. */
export const WINDOWS_ANCHORS: Readonly<Record<string, string>> = {
  USERPROFILE: '', APPDATA: 'appdata/roaming', LOCALAPPDATA: 'appdata/local',
  LOCALLOW: 'appdata/locallow', DOCUMENTS: 'documents', SAVEDGAMES: 'saved games',
  PUBLIC: 'public', PROGRAMDATA: 'programdata',
};

/** XDG base folders and the folder below the home folder they stand for. */
export const XDG_ANCHORS: Readonly<Record<string, string>> = {
  XDG_DATA_HOME: '.local/share', XDG_CONFIG_HOME: '.config',
  XDG_STATE_HOME: '.local/state', XDG_CACHE_HOME: '.cache',
};

export interface WideRule {
  path: string;
  workingDir?: string | null;
  include: string[];
}

const SEP = /[/\\]/;

/** What an anchor (`%NAME%`, `~`, `$NAME` or `${NAME}`) stands for below the profile; `''` for
 *  the profile itself and for any anchor not known here. */
export function anchorFolder(anchor: string): string {
  if (anchor.startsWith('%') && anchor.endsWith('%') && anchor.length >= 2) {
    return WINDOWS_ANCHORS[anchor.slice(1, -1).toUpperCase()] ?? '';
  }
  if (!anchor.startsWith('$')) return '';
  let name = anchor.slice(1);
  if (name.startsWith('{') && name.endsWith('}')) name = name.slice(1, -1);
  return Object.hasOwn(XDG_ANCHORS, name) ? XDG_ANCHORS[name] : '';
}

/** Whether Windows could read `segment` as the 8.3 form of another name. */
function shortName(segment: string): boolean {
  const stem = segment.replace(/[. ]+$/, '').split('.')[0];
  const at = stem.lastIndexOf('~');
  return at > 0 && /^\d+$/.test(stem.slice(at + 1)) && [...stem].length <= 8;
}

/** The rule's path with the folder it starts in: a path naming no place of its own is below
 *  `workingDir`. */
function placed(rule: WideRule): string {
  const first = rule.path.split(SEP)[0];
  const anchored = first.toLowerCase() === '{installdir}' || /^[~$]/.test(first) ||
    (first.startsWith('%') && first.split('%').length > 2);
  const dir = rule.workingDir;
  return dir && !anchored ? `${dir}/${rule.path}` : rule.path;
}

/** What follows the anchor, the anchor turned into its folder below the profile, and whether
 *  that is inside the install folder. */
function belowAnchor(path: string): { below: string; install: boolean } {
  const INSTALL = '{InstallDir}';
  if (path.slice(0, INSTALL.length).toLowerCase() === INSTALL.toLowerCase()) {
    return { below: path.slice(INSTALL.length), install: true };
  }
  let end = -1;
  if (path.startsWith('%') && path.indexOf('%', 1) >= 0) end = path.indexOf('%', 1) + 1;
  else if (/^[~$]/.test(path)) {
    const cut = path.search(SEP);
    end = cut < 0 ? path.length : cut;
  }
  if (end < 0) return { below: path, install: true };
  return { below: anchorFolder(path.slice(0, end)) + path.slice(end), install: false };
}

/** Whether the rule would take in much more than one game keeps. */
export function tooWideRule(rule: WideRule): boolean {
  const full = placed(rule);
  if (full.split(SEP).some(shortName)) return true;
  const { below, install } = belowAnchor(full);
  const segments = below.split(SEP).map((s) => s.replace(/[. ]+$/, '').toLowerCase()).filter(Boolean);
  if (!install && segments.length > 0 && (segments[0] === 'onedrive' || segments[0].startsWith('onedrive - '))) {
    segments.shift();
  }
  const folder = segments.join('/');
  if (install && folder === '') return rule.include.length === 0;
  return TOO_WIDE.has(folder);
}
