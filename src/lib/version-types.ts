// Installed version, update checks and DLC (lapis-core beta.5: lapis-version schema).

import type { ArtworkImage } from './artwork-types';
import type { GameEntity } from './types';

/** A depot and the manifest of it that is installed, both opaque digit strings. */
export interface DepotRef {
  depotId: string;
  manifestId: string | null;
}

export interface GameVersion {
  buildId: string | null;
  branch: string | null;
  label: string | null;
  updatedAt: string | null;
  depots: DepotRef[];
  /** Who named it; `null` on records from before it was kept. */
  source: 'provider' | 'manual' | null;
}

export interface DlcEntry {
  canonicalId: string | null;
  name: string;
  description: string | null;
  owned: boolean;
  installed: boolean;
  /** The player's choice; `null` follows `installed`. */
  activeOverride: boolean | null;
  /** Derived: the override, else `installed`. */
  active: boolean;
  sizeBytes: number | null;
  releasedOn: string | null;
  header: ArtworkImage | null;
}

/** The provider's last answer about the newest build. */
export interface VersionCheck {
  latestBuildId: string;
  branch: string | null;
  depots: DepotRef[];
  checkedAt: string;
  updateAvailable: boolean;
}

export interface InstalledVersionInput {
  buildId: string;
  branch?: string | null;
  label?: string | null;
  depots: DepotRef[];
}

/** The saves, pinned before an update changes the install. */
export interface PreUpdateSnapshot {
  saveId: string | null;
  change: 'noSaves' | 'firstSeen' | 'unchanged' | 'changedOutside';
  reason: string;
}

export interface VersionApi {
  /** `null` forgets the installed version. */
  setInstalledVersion(gameId: string, version: InstalledVersionInput | null): Promise<GameEntity>;
  checkLatestVersion(gameId: string): Promise<VersionCheck>;
  /** `reason`: `^[a-z][A-Za-z0-9]{0,31}$`. */
  snapshotBeforeUpdate(gameId: string, reason: string): Promise<PreUpdateSnapshot>;
  /** `null` goes back to following `installed`. */
  setDlcActive(gameId: string, dlcId: string, active: boolean | null): Promise<GameEntity>;
  /**
   * Whether any installed provider can update this game. v0.3.0 ships no updater, so the
   * Tauri adapter always answers `false`; only the preview says `true`.
   */
  updateProvider(gameId: string): Promise<boolean>;
  /** Updates the game through a provider. Never invoked while `updateProvider` is false. */
  updateGame(gameId: string): Promise<GameEntity>;
}
