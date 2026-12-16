// Per-game extension settings and run attributes need Lapis core beta.10; until the live
// adapter is wired, both refuse.

import type { GameExtensionSettingsApi } from '../extension-types';
import type { EngineError } from '../types';

export const needsCore = (): Promise<never> =>
  Promise.reject({
    code: 'lapis.needsCore',
    message: 'Needs Lapis core beta.10 or newer.',
  } satisfies EngineError);

export const tauriDiscord: GameExtensionSettingsApi = {
  gameExtensionSettings: () => needsCore(),
  setGameExtensionSettings: () => needsCore(),
};
