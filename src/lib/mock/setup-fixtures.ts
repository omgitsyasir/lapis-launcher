// What the preview's auto-detect finds: probes and save suggestions for the sample games that
// need setup, and fallbacks for the rest. Fixed data: no clock, no randomness.

import type { CompatProbe, ExeCandidate, SaveSuggestions, SuggestedRule } from '../compat-types';
import { probeSuggestions } from './rule-suggestions.ts';

const PROBED_AT = '2026-01-01T00:00:00Z';

const exe = (
  path: string, score: number, reasons: string[], sizeBytes: number,
  productName: string | null = null, fileVersion: string | null = null,
): ExeCandidate => ({ path, score, reasons, productName, fileVersion, sizeBytes });

/** Probes a re-scan fills in; none is pre-seeded, so the dialog shows detection happening. */
export const SETUP_PROBES: Record<string, CompatProbe> = {
  'gravel-and-ash': {
    exeCandidates: [
      exe('GravelAndAsh.exe', 96, ['next to steam_api64.dll', 'largest executable'], 58_720_256, 'Gravel & Ash', '1.2.0.0'),
      exe('GravelAndAsh_DX11.exe', 71, ['same name as the main program'], 57_671_680),
      exe('launcher/Launcher.exe', 40, ['name suggests a launcher'], 4_194_304),
    ],
    steamworks: {
      dll: 'steam_api64.dll', dllVersion: '7.51.12.9', sdkVersion: '>=1.53',
      interfaces: ['SteamUser021', 'SteamUserStats013'],
      features: { achievements: true, cloud: true, richPresence: false, multiplayer: false },
      featureSource: 'dll',
      libraries: ['steam_api64.dll'],
    },
    antiCheat: [],
    launchers: [],
    willUseEmu: true,
    probedAt: PROBED_AT,
    ...probeSuggestions('Gravel and Ash', true),
  },
  'golden-relay': {
    exeCandidates: [
      exe('GoldenRelay.exe', 90, ['only game-sized executable'], 31_457_280),
      exe('tools/Config.exe', 20, ['name suggests a helper'], 2_097_152),
    ],
    steamworks: null,
    antiCheat: [],
    launchers: [],
    willUseEmu: false,
    probedAt: PROBED_AT,
  },
};

/** What a re-scan or folder probe finds for a game without a fixture. */
export const GENERIC_SETUP_PROBE: CompatProbe = {
  exeCandidates: [
    exe('Game.exe', 80, ['largest executable'], 16_777_216),
    exe('Game_Launcher.exe', 45, ['name suggests a launcher'], 3_145_728),
    exe('tools/Updater.exe', 10, ['name suggests a helper'], 1_048_576),
  ],
  steamworks: null,
  antiCheat: [],
  launchers: [],
  willUseEmu: false,
  probedAt: PROBED_AT,
  ...probeSuggestions('Game', false),
};

const save = (path: string, resolved: string, exists: boolean, kind: 'save' | 'config' = 'save'): SuggestedRule => ({
  kind,
  os: 'windows',
  template: path,
  rule: { path: resolved, kind: 'File', os: ['windows'], include: kind === 'save' ? ['*.sav'] : [], recursive: true },
  resolvedPath: resolved,
  exists,
  skipped: null,
});

export const SETUP_SUGGESTIONS: Record<string, SaveSuggestions> = {
  'gravel-and-ash': {
    source: { page: 'Gravel & Ash', matchedBy: 'steamAppId' },
    manifest: { title: 'Gravel & Ash', matchedBy: 'storeId' },
    rules: [
      {
        ...save('{{p|localappdata}}/GravelAndAsh/Saves', 'C:/Users/preview/AppData/Local/GravelAndAsh/Saves', true),
        provider: 'ludusavi',
      },
      save('{{p|userprofile}}/Documents/Gravel and Ash/Campaign', 'C:/Users/preview/Documents/Gravel and Ash/Campaign', false),
      save('{{p|localappdata}}/GravelAndAsh/Config', 'C:/Users/preview/AppData/Local/GravelAndAsh/Config', true, 'config'),
      {
        kind: 'config', os: 'windows', template: '{{p|hkcu}}/Software/Plain Stone/Gravel and Ash',
        rule: null, resolvedPath: null, exists: false, skipped: 'Registry locations are not supported yet.',
      },
    ],
  },
};

/** One existing and one missing save location, named after the game. */
export function genericSuggestions(id: string): SaveSuggestions {
  return {
    source: { page: id, matchedBy: 'title' },
    rules: [
      save(`{{p|localappdata}}/${id}/Saves`, `C:/Users/preview/AppData/Local/${id}/Saves`, true),
      save(`{{p|userprofile}}/Documents/${id}/Saves`, `C:/Users/preview/Documents/${id}/Saves`, false),
    ],
  };
}
