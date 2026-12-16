// What a snapshot covers. Since lapis-core beta.8 each history entry carries its own
// `categories` (save, config, emulator; `[]` for older or remote entries). The per-game
// coverage derived from the game's config path rules and emulator binding is the fallback for
// an entry with none.

import type { GameEntity, SaveLineageEntry } from './types';

export type CoverageKind = 'saves' | 'config' | 'emulator';
export type SnapshotCategory = SaveLineageEntry['categories'][number];

export interface Coverage {
  kind: CoverageKind;
  label: string;
}

export function snapshotCoverage(
  game: Pick<GameEntity, 'configPaths'>, hasEmulatorSaves: boolean,
): Coverage[] {
  const items: Coverage[] = [{ kind: 'saves', label: 'Saves' }];
  if (game.configPaths?.some((rule) => rule.snapshot)) items.push({ kind: 'config', label: 'Config' });
  if (hasEmulatorSaves) items.push({ kind: 'emulator', label: 'Emulator saves' });
  return items;
}

const LABELS: Record<SnapshotCategory, string> = {
  save: 'Saves', config: 'Config', emulator: 'Emulator saves',
};

export const categoryLabel = (category: SnapshotCategory): string => LABELS[category];

/** The pills of one history entry: its own categories in order, else the fallback (inferred). */
export function entryCategories(
  entry: Pick<SaveLineageEntry, 'categories'>, fallback: Coverage[],
): { items: Coverage[]; inferred: boolean } {
  const own = entry.categories ?? [];
  if (own.length === 0) return { items: fallback, inferred: true };
  const kind: Record<SnapshotCategory, CoverageKind> = {
    save: 'saves', config: 'config', emulator: 'emulator',
  };
  return {
    items: own.map((category) => ({ kind: kind[category], label: categoryLabel(category) })),
    inferred: false,
  };
}

/** The lineage note as the panel shows it. */
export function lineageNote(note: string | null): string | null {
  return note === 'newly covered' ? 'New files covered (baseline, not a change)' : note;
}
