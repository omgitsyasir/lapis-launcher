// What a game's snapshots cover. The engine exposes no per-snapshot categories (SnapshotFile.category
// is manifest-only and SaveLineageEntry has none), so this derives it from launcher data: the game's
// config path rules and whether an emulator is bound.

import type { GameEntity } from './types';

export type CoverageKind = 'saves' | 'config' | 'emulator';

export function snapshotCoverage(
  game: Pick<GameEntity, 'configPaths'>, hasEmulatorSaves: boolean,
): { kind: CoverageKind; label: string }[] {
  const items: { kind: CoverageKind; label: string }[] = [{ kind: 'saves', label: 'Saves' }];
  if (game.configPaths?.some((rule) => rule.snapshot)) items.push({ kind: 'config', label: 'Config' });
  if (hasEmulatorSaves) items.push({ kind: 'emulator', label: 'Emulator saves' });
  return items;
}

/** The lineage note as the panel shows it. */
export function lineageNote(note: string | null): string | null {
  return note === 'newly covered' ? 'New files covered (baseline, not a change)' : note;
}
