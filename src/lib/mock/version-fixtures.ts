// The preview's installed versions, DLC and latest builds, by game id. All fixed.

import type { DepotRef, DlcEntry, GameVersion } from '../version-types';

export const FIXED_AT = '2026-01-01T00:00:00Z';

const depots: DepotRef[] = [{ depotId: '620001', manifestId: '7000000000000000001' }];

/** Games with an installed version. */
export const INSTALLED: Record<string, GameVersion> = {
  'ember-vault': {
    buildId: '4521', branch: null, label: '1.4.2', updatedAt: FIXED_AT, depots, source: 'provider',
  },
  tidewake: {
    buildId: '8810', branch: 'stable', label: null, updatedAt: FIXED_AT, source: 'manual',
    depots: [
      { depotId: '730001', manifestId: '8100000000000000002' },
      { depotId: '730002', manifestId: null },
    ],
  },
  // Installed, but its provider cannot say what is newest.
  'neon-courier': {
    buildId: '1207', branch: null, label: null, updatedAt: FIXED_AT, depots: [], source: 'provider',
  },
};

/** The newest build a provider reports; only these games can be checked. */
export const LATEST: Record<string, { buildId: string; branch: string | null }> = {
  'ember-vault': { buildId: '4602', branch: null },
  tidewake: { buildId: '8810', branch: 'stable' },
};

/** Games whose provider can also update them (mock only: v0.3.0 ships no updater). */
export const UPDATERS = new Set<string>(['ember-vault']);

/** Games whose provider answers a check with `version.unsupported`. */
export const UNSUPPORTED = new Set<string>(['neon-courier']);

const dlc = (
  canonicalId: string | null, name: string, installed: boolean, activeOverride: boolean | null = null,
): DlcEntry => ({
  canonicalId, name, description: null, owned: true, installed,
  activeOverride, active: activeOverride ?? installed, sizeBytes: 250_000_000, releasedOn: null, header: null,
});

/** Games with DLC the engine tracks. */
export const DLC: Record<string, DlcEntry[]> = {
  'saffron-skies': [
    dlc('steam:1900001', 'Night Routes', true),
    dlc('steam:1900002', 'Harbour Pack', false),
    dlc('steam:1900003', 'Lantern Fleet', true, false),
  ],
  'ember-vault': [
    dlc('steam:2100001', 'Cinder Crown', true),
    dlc('steam:2100002', 'Ashen Armoury', false, true),
    // No canonical id: it only matches a store item by name, and cannot be switched.
    dlc(null, 'Soundtrack Edition', true),
  ],
};
