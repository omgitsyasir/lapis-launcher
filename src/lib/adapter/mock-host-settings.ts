// The mock's host settings: an in-memory map that resets on reload.

import type { HostSettingsApi } from '../host-settings-types';
import type { EngineError } from '../types';

export function createMockHostSettings(): HostSettingsApi {
  const stored = new Map<string, unknown>();
  const snapshot = () => structuredClone(Object.fromEntries(stored));

  return {
    hostSettings: async () => snapshot(),
    setHostSettings: async (changes) => {
      if (typeof changes !== 'object' || changes === null || Array.isArray(changes)) {
        throw { code: 'hostSettings.invalid', message: 'changes must be an object' } satisfies EngineError;
      }
      for (const [key, value] of Object.entries(changes)) {
        if (value === null) stored.delete(key);
        else stored.set(key, structuredClone(value));
      }
      return snapshot();
    },
  };
}
