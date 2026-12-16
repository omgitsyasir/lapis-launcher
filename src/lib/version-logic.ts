// The installed-version rules, as lapis-core checks them (installed_version.rs), and what
// the Versions tab says about a check. Pure: no Svelte or Tauri.

import type { EngineError } from './types';
import type {
  DepotRef, GameVersion, InstalledVersionInput, PreUpdateSnapshot, VersionCheck,
} from './version-types';

export const PRE_UPDATE_REASON = 'preUpdate';
export const MAX_DEPOTS = 256;

const TOKEN = /^[A-Za-z0-9._-]{1,64}$/;
const DIGITS = /^[0-9]{1,20}$/;

export interface VersionDraft {
  buildId: string;
  branch: string;
  label: string;
  /** One depot per line: `depotId` or `depotId manifestId`. */
  depotsText: string;
}

export function draftOf(version: GameVersion | null): VersionDraft {
  return {
    buildId: version?.buildId ?? '',
    branch: version?.branch ?? '',
    label: version?.label ?? '',
    depotsText: (version?.depots ?? [])
      .map((depot) => (depot.manifestId ? `${depot.depotId} ${depot.manifestId}` : depot.depotId))
      .join('\n'),
  };
}

export type VersionResult = { ok: true; input: InstalledVersionInput } | { ok: false; error: string };

const TOKEN_TEXT = "1 to 64 letters, digits, '.', '_' or '-'.";

function parseDepots(text: string): { depots: DepotRef[] } | { error: string } {
  const depots: DepotRef[] = [];
  const seen = new Set<string>();
  for (const line of text.split('\n').map((item) => item.trim()).filter(Boolean)) {
    const parts = line.split(/[\s:]+/).filter(Boolean);
    const [depotId, manifestId] = parts;
    if (parts.length > 2 || depotId === undefined || !DIGITS.test(depotId)) {
      return { error: `Depot '${line}': a depot id is 1 to 20 digits, then an optional manifest id.` };
    }
    if (manifestId !== undefined && !DIGITS.test(manifestId)) {
      return { error: `Depot '${line}': a manifest id is 1 to 20 digits.` };
    }
    if (seen.has(depotId)) return { error: `Depot ${depotId} is listed twice.` };
    seen.add(depotId);
    depots.push({ depotId, manifestId: manifestId ?? null });
  }
  if (depots.length > MAX_DEPOTS) return { error: `There can be at most ${MAX_DEPOTS} depots.` };
  return { depots };
}

export function toVersionInput(draft: VersionDraft): VersionResult {
  const buildId = draft.buildId.trim();
  if (!TOKEN.test(buildId)) return { ok: false, error: `Build id: ${TOKEN_TEXT}` };
  const branch = draft.branch.trim() || null;
  if (branch !== null && !TOKEN.test(branch)) return { ok: false, error: `Branch: ${TOKEN_TEXT}` };
  const label = draft.label.trim() || null;
  // eslint-disable-next-line no-control-regex
  if (label !== null && ([...label].length > 64 || /[\u0000-\u001f\u007f-\u009f]/.test(label))) {
    return { ok: false, error: 'Label: up to 64 characters, no control characters.' };
  }
  const parsed = parseDepots(draft.depotsText);
  if ('error' in parsed) return { ok: false, error: parsed.error };
  return { ok: true, input: { buildId, branch, label, depots: parsed.depots } };
}

export type UpdateState = 'unchecked' | 'noInstalled' | 'upToDate' | 'updateAvailable';

export function updateState(version: GameVersion | null, check: VersionCheck | null): UpdateState {
  if (!check) return 'unchecked';
  const installed = version?.buildId ?? null;
  if (installed === null) return 'noInstalled';
  const newer = check.updateAvailable ?? installed !== check.latestBuildId;
  return newer ? 'updateAvailable' : 'upToDate';
}

export const NO_VERSIONS_TEXT = "Your metadata provider can't report versions";

export function checkErrorText(error: EngineError): { kind: 'unsupported' | 'error'; text: string } {
  if (error.code === 'version.unsupported' || error.code === 'metadata.noProvider') {
    return { kind: 'unsupported', text: NO_VERSIONS_TEXT };
  }
  return { kind: 'error', text: error.message };
}

export function snapshotToast(result: PreUpdateSnapshot): string {
  switch (result.change) {
    case 'noSaves':
      return 'No saves to snapshot yet';
    case 'unchanged':
      return 'These saves already have a snapshot';
    default:
      return 'Snapshot taken before updating';
  }
}

export function sourceLabel(source: GameVersion['source']): string {
  return source === 'provider' ? 'Metadata provider' : source === 'manual' ? 'Set by hand' : 'Unknown';
}
