import type { UpdateApi } from '../update-types';
import type { EngineError } from '../types';

const notConfigured = (): never => {
  throw {
    code: 'update.notConfigured',
    message: 'Updates are checked in the desktop app.',
  } satisfies EngineError;
};

/** The browser preview has no updater: it reports a version and refuses to check. */
export const mockUpdates: UpdateApi = {
  appInfo: async () => ({
    version: '0.1.0',
    updaterEnabled: false,
    updaterNote: 'Updates are checked in the desktop app.',
  }),
  checkUpdate: async () => notConfigured(),
  installUpdate: async () => notConfigured(),
};
