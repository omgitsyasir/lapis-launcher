// The mock's host settings: an in-memory map that resets on reload.

import type { HostSettingsApi } from '../host-settings-types';
import type { EngineError } from '../types';

/** Core's limits: 256 keys, and a value of at most 16 KiB. */
const MAX_KEYS = 256;
const MAX_VALUE_BYTES = 16 * 1024;

const tooLarge = (path: string): EngineError => ({
  code: 'settings.tooLarge',
  message: 'Those settings are too large.',
  data: { paths: [path] },
});

export function createMockHostSettings(): HostSettingsApi {
  const stored = new Map<string, unknown>();
  const snapshot = () => structuredClone(Object.fromEntries(stored));

  return {
    hostSettings: async () => snapshot(),
    setHostSettings: async (changes) => {
      if (typeof changes !== 'object' || changes === null || Array.isArray(changes)) {
        throw { code: 'hostSettings.invalid', message: 'changes must be an object' } satisfies EngineError;
      }
      const next = new Map(stored);
      for (const [key, value] of Object.entries(changes)) {
        if (value === null) next.delete(key);
        else next.set(key, structuredClone(value));
      }
      for (const [key, value] of next) {
        if (new TextEncoder().encode(JSON.stringify(value)).length > MAX_VALUE_BYTES) {
          throw tooLarge(`/${key}`);
        }
      }
      if (next.size > MAX_KEYS) throw tooLarge('/');
      stored.clear();
      for (const [key, value] of next) stored.set(key, value);
      return snapshot();
    },
  };
}
