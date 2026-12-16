// What a probe of a game's files finds (lapis-core beta.5: the GameProbe schema), and the
// save-path suggestions. `null` from `probeGame` means "not probed yet".

import type { ProcessorStatus } from './processor-types';

export type { ProcessorStatus } from './processor-types';

export interface ExeCandidate {
  /** Relative to the probed folder, `/`-separated. */
  path: string;
  score: number;
  reasons: string[];
  productName: string | null;
  fileVersion: string | null;
  sizeBytes: number;
}

export interface SteamworksFeatures {
  achievements: boolean;
  cloud: boolean;
  richPresence: boolean;
  multiplayer: boolean;
}

export interface SteamworksProbe {
  dll: string;
  dllVersion: string | null;
  /** `1.57`, `>=1.53` or `1.46-1.52`; `null` when unknown. */
  sdkVersion: string | null;
  interfaces: string[];
  features: SteamworksFeatures;
  featureSource: 'game' | 'dll';
  /** Every `steam_api` library found, relative with `/`, shallowest first; empty for a probe
   *  stored by an older engine. */
  libraries: string[];
}

export interface CompatProbe {
  exeCandidates: ExeCandidate[];
  steamworks: SteamworksProbe | null;
  antiCheat: string[];
  launchers: string[];
  willUseEmu: boolean;
  probedAt: string | null;
}

export interface WikiSource {
  page: string;
  matchedBy: 'steamAppId' | 'title';
}

export interface SuggestedRule {
  kind: 'save' | 'config';
  os: 'windows' | 'linux' | 'macos';
  template: string;
  rule: {
    path?: string;
    kind?: 'File' | 'Registry';
    os?: ('windows' | 'linux' | 'macos')[];
    workingDir?: string | null;
    isRegex?: boolean;
    include?: string[];
    recursive?: boolean;
    store?: string | null;
  } | null;
  resolvedPath: string | null;
  exists: boolean;
  skipped: string | null;
}

export interface SaveSuggestions {
  source: WikiSource | null;
  rules: SuggestedRule[];
}

/** What the pinned core can do; the wizard hides the steps whose flag is false. */
export interface EngineFeatures {
  achievementSources: boolean;
  configPaths: boolean;
}

export interface CompatApi {
  engineFeatures(): Promise<EngineFeatures>;
  /** The probe stored on the game; it runs none. */
  probeGame(gameId: string): Promise<CompatProbe | null>;
  /** Probes the game's folder again (installed-here games only). */
  rescanGame(gameId: string): Promise<CompatProbe>;
  /** Probes any folder. */
  probeFolder(path: string): Promise<CompatProbe>;
  suggestSavePaths(gameId: string): Promise<SaveSuggestions>;
  processorStatus(gameId: string): Promise<ProcessorStatus | null>;
}
