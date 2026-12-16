// The launch pipeline's wire types (lapis-engine v0.1.0-beta.3 plus the launcher's own commands).

import type { EngineError, GameState } from './types';

export type InstallOrigin = 'Transfer' | 'Adopted';

export interface OverlayLayer {
  providerKey: string;
  version: string | null;
  appliedAt: string;
  files: { relativePath: string; replacesOriginal: boolean }[];
}

/** The overlays on a game now, in the order applied. Empty: the install is untouched. */
export interface GameOverlay {
  layers: OverlayLayer[];
}

export interface Protection {
  drm: string[];
  antiCheat: string[];
  notice: string | null;
  requiresThirdPartyAccount: boolean;
}

export interface Identity {
  accountName: string;
  steamId64: string;
  language: string;
  /** Still the default made on first use. */
  generated: boolean;
}

export interface EmulatorCandidate {
  id: string;
  displayName: string;
  version: string;
  enabled: boolean;
  problem: string | null;
  /** Enabled with no problem: the engine will apply it. */
  usable: boolean;
  replaces: string[];
  adds: string[];
  rulesReadable: boolean;
  /** The canonical-id namespace the pack stands in for (`steam`); app ids come from it. */
  emulates: string | null;
  /** The pack stages its own settings at launch: its binding has no files. */
  prepare: boolean;
}

export interface PlayInfo {
  overlayBlocked: string[];
  overlayAskFirst: boolean;
  protectionNotice: string | null;
  suspendRefusal: string | null;
  canUninstall: boolean;
  canConfigureOverlay: boolean;
  installOrigin: InstallOrigin;
}

export interface EmulatorBinding {
  extensionId: string;
  appId: string | null;
  confirmed: boolean;
  files: string[];
  /** What to tell the user about the binding, e.g. achievements that did not fit. */
  notes: string[];
}

export interface EmulatorStatus {
  binding: EmulatorBinding | null;
  candidates: EmulatorCandidate[];
  suggestedAppId: string | null;
  info: PlayInfo;
  /** Folders (relative, '' is the game folder) holding the library to replace. */
  targets: string[] | null;
  scanError: EngineError | null;
}

export interface UninstallChoice {
  files: boolean;
  saves: boolean;
  snapshots: boolean;
  media: boolean;
  removeRecord: boolean;
  allowAdopted: boolean;
}

export type UninstallCategory =
  'Files' | 'Saves' | 'ConfigProfiles' | 'Caches' | 'Snapshots' | 'Media';

export type KeptReason = 'SharedFolder' | 'Link' | 'UnresolvedRule' | 'Missing' | 'Changed';

export interface UninstallItem {
  category: UninstallCategory;
  path: string;
  /** The whole tree below the path goes. */
  folder: boolean;
  bytes: number;
}

export interface UninstallKept {
  category: UninstallCategory;
  path: string;
  reason: KeptReason;
}

export interface UninstallPlan {
  gameId: string;
  items: UninstallItem[];
  kept: UninstallKept[];
  safetySnapshot: boolean;
  removeRecord: boolean;
  /** `null` when the record is removed. */
  stateAfter: GameState | null;
}

export interface UninstallReport {
  gameId: string;
  removed: UninstallItem[];
  kept: UninstallKept[];
  safetySaveId: string | null;
  recordRemoved: boolean;
}

export interface PlayApi {
  getIdentity(): Promise<Identity>;
  setIdentity(identity: Identity): Promise<Identity>;
  /** A new fake Steam ID; an explicit player action. */
  regenerateSteamId(): Promise<Identity>;
  emulatorStatus(gameId: string): Promise<EmulatorStatus>;
  /**
   * Refused with `emulator.notConfirmed` unless `confirmed` is true. A `prepare` pack takes the
   * game's canonical id as its app id: a game outside the pack's namespace is relinked to the
   * typed id; one already on another id there is refused with `emulator.appIdConflict` unless
   * `relink` (default false) is true. Other packs ignore `relink`.
   */
  bindEmulator(
    gameId: string, extensionId: string, appId: string, confirmed: boolean, relink?: boolean,
  ): Promise<EmulatorStatus>;
  clearEmulator(gameId: string): Promise<EmulatorStatus>;
  playInfo(gameId: string): Promise<PlayInfo>;
  suspendGame(gameId: string): Promise<void>;
  resumeGame(gameId: string): Promise<void>;
  uninstallPlan(gameId: string, choice: UninstallChoice): Promise<UninstallPlan>;
  uninstallGame(gameId: string, choice: UninstallChoice): Promise<UninstallReport>;
}
