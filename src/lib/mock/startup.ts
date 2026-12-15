import type { StartupReport } from '../types';

/** What the engine reports on open in the preview, with one bundled package that failed. */
export function mockStartupReport(): StartupReport {
  return {
    deviceId: 'MOCK-DEVICE-AAAA',
    transfers: { interrupted: [], committed: [], failed: [] },
    launches: { stillRunning: [], failed: [] },
    extensionErrors: [],
    bundled: {
      installed: [],
      updated: ['lapis-hud'],
      failed: [
        {
          file: 'lapis-remote-store.zip',
          reason: 'The package is for another platform version of Lapis.',
        },
      ],
    },
  };
}
