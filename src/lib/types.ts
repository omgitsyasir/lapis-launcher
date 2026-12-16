// The engine's wire types (lapis-engine v0.1.0-beta.5), field for field.

import type { ArtworkImage, ArtworkScreenshot, ArtworkTrailer } from './artwork-types';
import type { CompatApi, CompatProbe } from './compat-types';
import type { GameDetails } from './media-types';
import type { GameProcessor, ProcessorApi, ProcessorRecord, ProcessorTrigger } from './processor-types';
import type { LaunchAction, LibraryEditApi, SavePathRule } from './edit-types';
import type { ExtensionConfigApi, ExtensionInstallApi } from './extension-types'; import type { AchievementSource, AchievementSourcesApi } from './achievement-types'; import type { ConfigPathRule, ConfigPathsApi } from './config-path-types';
import type { GameSetupApi, SetupStatus } from './install-types'; import type { P2pApi } from './p2p-types';
import type { ScriptsApi, GameScripts } from './script-types'; import type { SearchApi } from './search-types';
import type { RegistryApi } from './registry-types'; import type { UpdateApi } from './update-types';
import type { DlcEntry, GameVersion, VersionApi, VersionCheck } from './version-types';
import type { EffectiveDetails, UserDetails, UserDetailsApi } from './user-types';
import type { GameOverlay, InstallOrigin, PlayApi, Protection } from './play-types';

export type GameState =
  | 'Catalog' | 'Available' | 'Queued' | 'Transferring'
  | 'Staged' | 'Installed' | 'Running' | 'Suspended' | 'Broken';

export type TransferState =
  | 'Queued' | 'Running' | 'Paused' | 'Completed' | 'Failed' | 'Cancelled' | 'Interrupted';

export type TransferKind = 'ServerDownload' | 'ToolRun' | 'Depot' | 'Swarm' | 'Packaging';

export type ExtensionKind =
  | 'Overlay' | 'Acquisition' | 'MetadataProvider' | 'Companion' | 'Remote' | 'Service';

/** Where an extension came from; `bundled` ones ship with the launcher. */
export type ExtensionSource = 'bundled' | 'github' | 'file' | 'folder';

export type { ArtworkImage } from './artwork-types';
export type {
  DepotRef, DlcEntry, GameVersion, InstalledVersionInput, PreUpdateSnapshot, VersionCheck,
} from './version-types';

export interface DevicePlaytime {
  seconds: number;
  sessions: number;
  firstPlayed: string | null;
  lastPlayed: string | null;
}

/** Only what the launcher reads of the engine's `GameEntity`. */
export interface GameEntity {
  id: string;
  canonicalId: string;
  title: string;
  state: GameState;
  stateDetail: string | null;
  installDir: string | null;
  installOrigin: InstallOrigin;
  installSizeBytes: number | null;
  metadata: {
    description: string | null;
    shortDescription: string | null;
    developers: string[];
    genres: string[];
    protection?: Protection;
    multiplayerModes?: { mode: string }[];
    sortTitle?: string | null;
    releasedOn?: string | null;
    publishers?: string[];
    tags?: string[];
  };
  overlay: GameOverlay;
  artwork: {
    images: ArtworkImage[];
    logoPosition?: { pin: string; widthPct: number; heightPct: number } | null;
    logo?: ArtworkImage | null;
    screenshots?: ArtworkScreenshot[];
    trailers?: ArtworkTrailer[];
  };
  version?: GameVersion | null;
  /** The provider's newest build, when one was found. */
  availableVersion?: GameVersion | null;
  versionCheck?: VersionCheck | null;
  /** The last folder probe, if one ran. */
  probe?: CompatProbe | null;
  processor?: GameProcessor;
  dlc?: DlcEntry[];
  /** The only names a `LaunchRequest` may carry. The preview's games have none. */
  actions?: LaunchAction[];
  savePaths?: SavePathRule[];
  achievementSources?: AchievementSource[]; configPaths?: ConfigPathRule[];
  playtime: { devices: Record<string, DevicePlaytime> };
  /** The player's overrides and what is shown. */
  user?: UserDetails;
  effective?: EffectiveDetails;
  scripts?: GameScripts;
  capabilities: {
    canPlay: boolean; canUninstall: boolean; canConfigureOverlay: boolean; canShareP2P?: boolean; setup: SetupStatus;
    canRescan?: boolean; canVerify?: boolean;
  };
}

export interface TransferJob {
  id: string;
  kind: TransferKind;
  state: TransferState;
  gameId: string | null;
  title: string;
  driverKey: string; sourceLabel: string | null; destination: string | null;
  steps: { name: string; state: TransferState; progress: number | null }[];
  bytesDone: number;
  bytesTotal: number | null;
  bytesPerSecond: number | null;
  logTail: string[];
  error: { code: string; message: string; retryable: boolean; action: string | null } | null;
  pendingCommit: object | null;
  attempt: number;
  createdAt: string;
  updatedAt: string;
}

export interface SaveLineageEntry {
  gameId: string;
  provider: string;
  saveId: string;
  parentSaveId: string | null;
  deviceId: string | null;
  savedAt: string;
  recordedAt: string;
  note: string | null;
  /** What the player calls it. */
  label: string | null;
  sizeBytes: number | null;
  /** Set aside because a restore was about to replace it. */
  conflict: boolean; categories: ('save' | 'config' | 'emulator')[]; // [] = older or remote entry
}

export type LaunchNotice =
  | { type: 'conflictCopy'; saveId: string }
  | { type: 'changedOutside' | 'skippedLinks' | 'skippedSaveRules' | 'overlayRemoved' }
  | { type: 'prefixNotInitialised' | 'sessionNotRecorded' | 'scriptsSkipped' }
  | { type: 'skippedConfigSession'; gameId: string; reason: string }
  | { type: 'scriptFailed'; hook: 'preLaunch' | 'postLaunch' | 'postExit'; reason: string }
  | { type: 'processorSkipped'; code: string; reason: string };

export interface EngineError {
  code: string;
  message: string;
  notices?: LaunchNotice[];
}

export interface LaunchRequest {
  gameId: string;
  /** A launch action by name; the primary one if absent. */
  action?: string;
}

export interface LaunchResult {
  sessionId: string | null;
  pid: number | null;
  notices: LaunchNotice[];
}

export interface SnapshotResult {
  fingerprint: string | null;
  change: 'noSaves' | 'firstSeen' | 'unchanged' | 'changedOutside';
  skippedLinks: string[];
  conflictCopy: string | null;
}

export interface RestoreResult { diverged: boolean; preserved: string | null }

export interface ExitSummary {
  exitCode: number | null;
  playedSeconds: number;
  saveId: string | null;
  notices: LaunchNotice[];
  errors: string[];
  detached: boolean;
}

export interface Diagnostic {
  id: number;
  runId: string;
  time: string;
  level: 'info' | 'warning' | 'error';
  source: 'engine' | 'recovery' | 'extension' | 'launch' | 'transfer';
  code: string;
  message: string;
  game: string | null;
}

export type ConflictReason = 'conflictCopy' | 'changedOutside' | 'diverged';

export type EngineEvent =
  | { type: 'extensionConfigChanged'; id: string }
  | { type: 'transferChanged'; job: TransferJob }
  | { type: 'transferRemoved'; id: string }
  | { type: 'gameStarted'; gameId: string; sessionId: string | null; pid: number | null }
  | { type: 'gameExited'; gameId: string; summary: ExitSummary }
  | { type: 'gameStateChanged'; gameId: string; state: GameState | null }
  | { type: 'gameChanged'; gameId: string }
  | { type: 'gameSuspended'; gameId: string }
  | { type: 'gameResumed'; gameId: string }
  | { type: 'achievementUnlocked'; gameId: string; apiName: string; unlockedAt: string; source?: string }
  | {
      type: 'richPresence';
      gameId: string;
      platform: string;
      status: string | null;
      fields: Record<string, string>;
    }
  | { type: 'processorStarted'; gameId: string; toolId: string; trigger: ProcessorTrigger }
  | { type: 'processorFinished'; gameId: string; record: ProcessorRecord }
  | { type: 'diagnostic'; diagnostic: Diagnostic }
  | { type: 'saveConflict'; gameId: string; reason: ConflictReason; saveId: string | null }
  | { type: 'extensionsChanged' | 'connectivityChanged' | 'resync' | 'shutDown' };

export interface InstalledExtension {
  id: string;
  version: string;
  kind: ExtensionKind;
  displayName: string;
  enabled: boolean;
  isExecutable: boolean;
  folder: string;
  permissions: ('network' | 'server' | 'gameFiles')[];
  /** Why it can't be used, for people. */
  problem: string | null;
  /** Capabilities such as `acquisition:steam`. */
  provides: string[];
  /** `folder`, or where a release came from. */
  sourceKey: string;
  source: ExtensionSource;
  installedAt: string;
}

export interface ExtensionLoadError {
  folder: string;
  extensionId: string | null;
  message: string;
}

export interface ExtensionsOverview {
  extensions: InstalledExtension[];
  errors: ExtensionLoadError[];
}

/** What installing the bundled extension zips did on open. */
export interface BundledReport {
  installed: string[];
  updated: string[];
  failed: { file: string; reason: string }[];
}

export interface StartupReport {
  deviceId: string;
  runId?: string;
  transfers: { interrupted: string[]; committed: string[]; failed: { id: string; reason: string }[] };
  launches: {
    stillRunning: string[];
    failed: { gameId: string | null; reason: string }[];
    strippedOverlays?: string[];
    resumed?: string[];
  };
  extensionErrors: ExtensionLoadError[];
  bundled?: BundledReport;
}

export interface EngineStatus {
  connected: boolean;
  error: EngineError | null;
  report: StartupReport | null;
  notices: string[];
}

export interface PlaytimeDay { date: string; minutes: number }

export interface LapisApi
  extends LibraryEditApi, ExtensionInstallApi, ExtensionConfigApi, PlayApi, P2pApi, UpdateApi, SearchApi, UserDetailsApi,
    GameSetupApi, ScriptsApi, CompatApi, VersionApi, ProcessorApi, RegistryApi, AchievementSourcesApi, ConfigPathsApi {
  status(): Promise<EngineStatus>;
  listGames(): Promise<GameEntity[]>;
  getGame(id: string): Promise<GameEntity | null>;
  /** Store data the engine does not carry, or `null` when there is none. */
  gameDetails(canonicalId: string): Promise<GameDetails | null>;
  /** Turns an asset path into a URL the window can load. */
  assetUrl(path: string): string;
  launchGame(request: LaunchRequest): Promise<LaunchResult>;
  stopGame(gameId: string): Promise<void>;
  listTransfers(limit: number): Promise<TransferJob[]>;
  pauseTransfer(id: string): Promise<TransferJob>;
  resumeTransfer(id: string): Promise<TransferJob>;
  cancelTransfer(id: string): Promise<TransferJob>;
  discardTransfer(id: string): Promise<void>;
  snapshotSaves(request: LaunchRequest): Promise<SnapshotResult>;
  restoreSaves(request: LaunchRequest, saveId: string): Promise<RestoreResult>;
  saveHistory(gameId: string, limit: number): Promise<SaveLineageEntry[]>;
  listSaves(limitPerGame: number): Promise<SaveLineageEntry[]>;
  listExtensions(): Promise<ExtensionsOverview>;
  reloadExtensions(): Promise<void>;
  setExtensionEnabled(id: string, enabled: boolean): Promise<void>;
  /** Daily playtime for the past year on this device (live: engine play history; mock: fixed
   *  data); `null` when it could not be read. */
  playtimeDays(): Promise<PlaytimeDay[] | null>;
  subscribe(handler: (event: EngineEvent) => void): Promise<() => void>;
}
