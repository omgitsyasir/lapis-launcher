// The preview's installed versions, DLC and latest builds, by game id. All fixed.

import type { DlcEntry, GameVersion } from '../version-types';

export const FIXED_AT = '2026-01-01T00:00:00Z';

const depots = [{ depotId: '620001', manifestId: '7000000000000000001' }];

/** Games with an installed version. */
export const INSTALLED: Record<string, GameVersion> = {
  'ember-vault': {
    buildId: '4521', branch: null, label: '1.4.2', updatedAt: FIXED_AT, depots, source: 'provider',
  },
};

/** The newest build a provider reports; only these games can be checked. */
export const LATEST: Record<string, { buildId: string; branch: string | null }> = {
  'ember-vault': { buildId: '4602', branch: null },
};

const dlc = (
  steamId: number, name: string, installed: boolean,
): DlcEntry => ({
  canonicalId: `steam:${steamId}`, name, description: null, owned: true, installed,
  activeOverride: null, active: installed, sizeBytes: 250_000_000, releasedOn: null, header: null,
});

/** Games with DLC: one installed, one not. */
export const DLC: Record<string, DlcEntry[]> = {
  'saffron-skies': [dlc(1_900_001, 'Night Routes', true), dlc(1_900_002, 'Harbour Pack', false)],
};
