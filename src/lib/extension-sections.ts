// Pure helpers for the Extensions view: official vs added, permissions in words, repo input.

import type { ExtensionSource, InstalledExtension } from './types';

const GITHUB_SHAPE = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})\/[A-Za-z0-9._-]{1,100}$/;
const GITHUB_URL = /^(?:https?:\/\/)?(?:www\.)?github\.com\/(.+)$/i;

const PERMISSION_LINES: Record<InstalledExtension['permissions'][number], string> = {
  network: 'Use the network',
  server: 'Accept connections from other devices',
  gameFiles: 'Read and change game files',
};

const SOURCE_LABELS: Record<ExtensionSource, string> = {
  bundled: 'Official',
  github: 'GitHub',
  file: 'File',
  folder: 'Folder',
};

const byName = (a: InstalledExtension, b: InstalledExtension): number =>
  a.displayName.localeCompare(b.displayName, undefined, { sensitivity: 'base' });

/** Official (shipped with the launcher) and added (everything else), each by name. */
export function splitBySource(list: InstalledExtension[]): {
  official: InstalledExtension[];
  added: InstalledExtension[];
} {
  return {
    official: list.filter((item) => item.source === 'bundled').sort(byName),
    added: list.filter((item) => item.source !== 'bundled').sort(byName),
  };
}

/** Official extensions can be turned off, not removed. */
export const canUninstall = (extension: InstalledExtension): boolean => extension.source !== 'bundled';

/** What the extension may do, in words; one line when it asks for nothing. */
export function permissionLines(extension: InstalledExtension): string[] {
  const lines = extension.permissions.map((permission) => PERMISSION_LINES[permission]);
  if (extension.isExecutable) lines.unshift('Runs a program on this computer');
  return lines.length ? lines : ['Asks for no permissions'];
}

export const sourceLabel = (source: ExtensionSource): string => SOURCE_LABELS[source];

/** Whether `text` looks like `owner/repo`. */
export const isRepoShape = (text: string): boolean => GITHUB_SHAPE.test(text.trim());

/** `owner/repo` from `owner/repo` or a GitHub address of it; `null` for anything else. */
export function parseRepoInput(text: string): string | null {
  const trimmed = text.trim();
  const url = GITHUB_URL.exec(trimmed);
  const path = (url ? (url[1] ?? '') : trimmed).split(/[?#]/, 1)[0] ?? '';
  const [owner = '', name = '', ...extra] = path.split('/');
  // Past `owner/repo` only a trailing slash, or `releases...` / any page of a GitHub address.
  const tail = extra.filter(Boolean);
  if (tail.length > 0 && !url && tail[0] !== 'releases') return null;
  const repo = `${owner}/${name.replace(/\.git$/i, '')}`;
  return isRepoShape(repo) ? repo : null;
}
