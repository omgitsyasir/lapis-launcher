// Launch options and save rules, from the PICS config and UFS sections.

import type { LaunchProfile, SaveRule } from '../../src/lib/media-types.ts';
import { parseArgs } from '../../src/lib/launch-args.ts';
import { indexed, record, text, type Json } from './values.ts';

/** Windows options the player can use: no beta branches, no other OS, no repeats. */
export function launchProfiles(config: unknown, title: string): LaunchProfile[] {
  const profiles: LaunchProfile[] = [];
  const seen = new Set<string>();
  const names = new Set<string>();
  for (const entry of indexed(record(config).launch).map(record)) {
    const rules = record(entry.config);
    const os = text(rules.oslist);
    if (text(rules.betakey) || (os && !os.split(',').includes('windows'))) continue;
    const executable = text(entry.executable);
    if (!executable) continue;
    const args = text(entry.arguments);
    const requiresDlc = text(rules.ownsdlc) !== null;
    const key = JSON.stringify([executable.replace(/\\/g, '/').toLowerCase(), args, requiresDlc]);
    if (seen.has(key)) continue;
    seen.add(key);
    const base =
      text(entry.description) ?? text(record(entry.description_loc).english) ?? title;
    let name = base;
    for (let n = 2; names.has(name); n += 1) name = `${base} (${n})`;
    names.add(name);
    profiles.push({ name, executable, arguments: parseArgs(args ?? ""), requiresDlc });
  }
  return profiles;
}

const ROOTS: Record<string, string> = {
  winmydocuments: 'Documents',
  winappdataroaming: '%APPDATA%',
  winappdatalocal: '%LOCALAPPDATA%',
  winappdatalocallow: '%USERPROFILE%/AppData/LocalLow',
  winsavedgames: 'Saved Games',
  gameinstall: 'Game folder',
  windowshome: '%USERPROFILE%',
  machome: 'Home',
  macappsupport: 'Application Support',
  linuxhome: 'Home',
  linuxxdgdatahome: '$XDG_DATA_HOME',
};

const rootLabel = (root: string): string => ROOTS[root.toLowerCase()] ?? root;

const join = (...parts: (string | null)[]): string =>
  parts
    .filter((part): part is string => !!part)
    .join('/')
    .replace(/\\/g, '/')
    .replace(/\{64BitSteamID\}/g, '<Steam ID>')
    .replace(/\/{2,}/g, '/');

/** Where the same rule points on another OS. */
function override(change: Json, path: string | null): { os: string; location: string } {
  let moved = path ?? '';
  for (const transform of indexed(change.pathtransforms).map(record)) {
    const find = text(transform.find);
    if (find) moved = moved.replace(find, () => text(transform.replace) ?? '');
  }
  const root = text(change.useinstead) ?? text(change.root) ?? '';
  const os = text(change.os) ?? 'Other';
  return { os, location: join(rootLabel(root), text(change.addpath), moved) };
}

export function saveRules(ufs: unknown): SaveRule[] {
  const overrides = indexed(record(ufs).rootoverrides).map(record);
  return indexed(record(ufs).savefiles)
    .map(record)
    .flatMap((rule) => {
      const root = text(rule.root);
      const pattern = text(rule.pattern);
      if (!root || !pattern) return [];
      const path = text(rule.path);
      const platforms = indexed(rule.platforms).map(text).filter(Boolean).join(', ');
      return [
        {
          location: join(rootLabel(root), path),
          pattern,
          recursive: text(rule.recursive) === '1',
          platforms: platforms || null,
          overrides: overrides
            .filter((change) => text(change.root)?.toLowerCase() === root.toLowerCase())
            .map((change) => override(change, path)),
        },
      ];
    });
}
