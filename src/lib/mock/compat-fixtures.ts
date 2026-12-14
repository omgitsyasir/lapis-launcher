// What the preview's compatibility probe finds, by game id. Other games are not known.

import type { CompatProbe, ProcessorStatus } from '../compat-types';

const NONE = { exeCandidates: [], antiCheat: [], launchers: [] };

export const PROBES: Record<string, CompatProbe> = {
  'ember-vault': {
    ...NONE,
    exeCandidates: [{ path: 'bin/EmberVault.exe', score: 0.97 }, { path: 'tools/crashreport.exe', score: 0.12 }],
    steamworks: {
      dll: 'steam_api64.dll',
      sdkVersion: '1.57',
      features: { achievements: true, cloud: true, richPresence: true, multiplayer: false },
    },
    willUseEmu: true,
  },
  'rosewire-arena': {
    ...NONE,
    exeCandidates: [{ path: 'Rosewire.exe', score: 0.94 }],
    steamworks: {
      dll: 'steam_api64.dll',
      sdkVersion: '1.55',
      features: { achievements: true, cloud: false, richPresence: false, multiplayer: true },
    },
    antiCheat: ['Easy Anti-Cheat'],
    willUseEmu: true,
  },
  // No steam_api: the fixture role 'noDll'.
  tidewake: { ...NONE, exeCandidates: [{ path: 'Tidewake.exe', score: 0.9 }], steamworks: null, willUseEmu: false },
  'neon-courier': {
    ...NONE,
    exeCandidates: [{ path: 'NeonCourier.exe', score: 0.95 }],
    steamworks: {
      dll: 'steam_api64.dll',
      sdkVersion: '1.58',
      features: { achievements: true, cloud: true, richPresence: false, multiplayer: true },
    },
    launchers: ['Ubisoft Connect'],
    willUseEmu: true,
  },
};

export const PROCESSOR: Record<string, ProcessorStatus> = {
  'ember-vault': 'applied',
  tidewake: 'off',
  'rosewire-arena': 'notNeeded',
  'neon-courier': 'notNeeded',
};
