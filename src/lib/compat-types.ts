// What a compatibility probe of a game's files finds. `null` from the API means "not known",
// which is what every adapter without a probe answers.

export interface ExeCandidate {
  path: string;
  score: number;
}

export interface SteamworksFeatures {
  achievements: boolean;
  cloud: boolean;
  richPresence: boolean;
  multiplayer: boolean;
}

export interface SteamworksProbe {
  dll: string;
  sdkVersion: string | null;
  features: SteamworksFeatures;
}

export interface CompatProbe {
  exeCandidates: ExeCandidate[];
  steamworks: SteamworksProbe | null;
  antiCheat: string[];
  launchers: string[];
  willUseEmu: boolean;
}

export type ProcessorStatus = 'applied' | 'notNeeded' | 'failed' | 'off' | 'pending';

export interface CompatApi {
  probeGame(gameId: string): Promise<CompatProbe | null>;
  processorStatus(gameId: string): Promise<ProcessorStatus | null>;
}
