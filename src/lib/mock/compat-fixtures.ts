// What the preview's compatibility probe finds, by game id, in the engine's GameProbe shape.
// Everything is fixed: no clock, no randomness. Other games get GENERIC_PROBE on a re-scan.

import type {
  CompatProbe, EngineFeatures, ExeCandidate, SaveSuggestions, SteamworksProbe,
} from '../compat-types';
import { GENERIC_SETUP_PROBE, SETUP_SUGGESTIONS, genericSuggestions } from './setup-fixtures.ts';
import type { GameProcessor, ProcessorRecord, ProcessorStatus, ProcessorTool } from '../processor-types';

/** None by default; `?features=achievementSources,configPaths` turns them on in the preview. */
export function mockFeatures(search?: string): EngineFeatures {
  const query = search ?? (typeof window === 'undefined' ? '' : window.location.search);
  const on = new Set((new URLSearchParams(query).get('features') ?? '').split(','));
  return { achievementSources: on.has('achievementSources'), configPaths: on.has('configPaths') };
}

export const PROBED_AT = '2026-01-01T00:00:00Z';
const NONE = { exeCandidates: [], antiCheat: [], launchers: [], probedAt: PROBED_AT };

const exe = (path: string, score: number, reasons: string[], sizeBytes: number): ExeCandidate => ({
  path, score, reasons, productName: null, fileVersion: null, sizeBytes,
});

const steamworks = (
  sdkVersion: string,
  features: [achievements: boolean, cloud: boolean, richPresence: boolean, multiplayer: boolean],
): SteamworksProbe => ({
  dll: 'steam_api64.dll',
  dllVersion: '7.51.12.9',
  sdkVersion,
  interfaces: ['SteamUser021', 'SteamUserStats013'],
  features: {
    achievements: features[0], cloud: features[1], richPresence: features[2], multiplayer: features[3],
  },
  featureSource: 'dll',
  libraries: ['steam_api64.dll'],
});

export const PROBES: Record<string, CompatProbe> = {
  'ember-vault': {
    ...NONE,
    exeCandidates: [
      exe('bin/EmberVault.exe', 97, ['next to steam_api64.dll', 'largest executable'], 41_943_040),
      exe('tools/crashreport.exe', 12, ['name suggests a helper'], 1_048_576),
    ],
    steamworks: steamworks('1.57', [true, true, true, false]),
    willUseEmu: true,
  },
  'rosewire-arena': {
    ...NONE,
    exeCandidates: [exe('Rosewire.exe', 94, ['next to steam_api64.dll'], 28_311_552)],
    steamworks: steamworks('1.55', [true, false, false, true]),
    antiCheat: ['Easy Anti-Cheat'],
    willUseEmu: true,
  },
  // No steam_api: the fixture role 'noDll'.
  tidewake: {
    ...NONE,
    exeCandidates: [exe('Tidewake.exe', 90, ['only executable'], 19_922_944)],
    steamworks: null,
    willUseEmu: false,
  },
  'neon-courier': {
    ...NONE,
    exeCandidates: [exe('NeonCourier.exe', 95, ['next to steam_api64.dll'], 33_554_432)],
    steamworks: steamworks('1.58', [true, true, false, true]),
    launchers: ['Ubisoft Connect'],
    willUseEmu: true,
  },
};

/** What a re-scan finds for a game without a fixture of its own. */
export const GENERIC_PROBE: CompatProbe = GENERIC_SETUP_PROBE;

/** What probing a folder by path finds. */
export const FOLDER_PROBE: CompatProbe = GENERIC_SETUP_PROBE;

/** Save-path suggestions: sample games have some; any other game gets a generic pair. */
export const SUGGESTIONS: Record<string, SaveSuggestions> = {
  'ember-vault': {
    source: { page: 'Ember Vault', matchedBy: 'title' },
    rules: [
      {
        kind: 'save', os: 'windows', template: '{{p|localappdata}}/EmberVault/Saves',
        rule: { path: '%LOCALAPPDATA%/EmberVault/Saves', kind: 'File', os: ['windows'], include: ['*.sav'], recursive: true },
        resolvedPath: 'C:/Users/preview/AppData/Local/EmberVault/Saves', exists: true, skipped: null,
      },
      {
        kind: 'config', os: 'windows', template: '{{p|game}}/config.ini',
        rule: null, resolvedPath: null, exists: false, skipped: 'It names a file, not a folder.',
      },
    ],
  },
};

export const suggestionsFor = (id: string): SaveSuggestions =>
  structuredClone(SUGGESTIONS[id] ?? SETUP_SUGGESTIONS[id] ?? genericSuggestions(id));

const SHA = 'a'.repeat(64);
export const FIXED_RUN_AT = '2026-01-01T00:00:00Z';
export const SAMPLE_TOOL = 'sample-tool';
export const LAA_TOOL = 'laa-patch';
export const FAILED_MESSAGE =
  'The tool exited with code 3: the executable is not packed with a supported format.';

/** The tools the preview has set up, so enabling the processor works out of the box. */
export const SAMPLE_TOOLS: ProcessorTool[] = [
  {
    id: SAMPLE_TOOL,
    name: 'Sample processor',
    path: 'C:\\Tools\\sample-processor.exe',
    args: '"{input}" "{output}"',
    outputPattern: 'out/{exeName}',
    timeoutSec: 60,
  },
  {
    id: LAA_TOOL,
    name: '4GB patch',
    path: 'C:\\Tools\\4gb_patch.exe',
    args: '--quiet "{input}" --out "{output}" --workdir "{dir}"',
    outputPattern: 'out/{exeName}',
    timeoutSec: 120,
  },
];

export const record = (
  status: ProcessorRecord['status'], toolId: string, exeName = 'game.exe',
): ProcessorRecord => ({
  status,
  sourceSha256: SHA,
  toolId,
  outputPath: status === 'applied' ? `exe-cache/${SHA}/${toolId}/${exeName}` : null,
  ranAt: FIXED_RUN_AT,
  message:
    status === 'notNeeded' ? 'the tool left the executable as it was' : status === 'failed' ? FAILED_MESSAGE : null,
});

const PROCESSOR: Record<string, ProcessorStatus> = {
  'ember-vault': 'applied',
  'saffron-skies': 'pending',
  tidewake: 'off',
  'rosewire-arena': 'notNeeded',
  'neon-courier': 'failed',
};

/** What a re-run ends in; any game not listed here applies. */
export const RERUN_OUTCOME: Record<string, ProcessorRecord['status']> = { 'neon-courier': 'failed' };

/** The processor member of a sample game, or `undefined` for a game without one. */
export function processorFixture(id: string): GameProcessor | undefined {
  const status = PROCESSOR[id];
  if (!status) return undefined;
  const enabled = status !== 'off';
  const stored = enabled && status !== 'pending';
  return {
    enabled, toolId: enabled ? SAMPLE_TOOL : null, exe: null, status,
    record: stored ? record(status as ProcessorRecord['status'], SAMPLE_TOOL) : null,
  };
}
