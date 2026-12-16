// "Match my other devices": appearance travels as host settings keys, one per field.

import { parseSettings, type ThemeSettings } from './persist.ts';

const PREFIX = 'appearance.';

/** "From the artwork" (no accent override): a null would delete the key, so it travels as this word. */
export const ARTWORK_ACCENT = 'artwork';

/** Whether this device's own sync switch travels: it does not, each device chooses. */
type Synced = Omit<ThemeSettings, 'appearanceSync'>;

export function toHostChanges(settings: ThemeSettings): Record<string, unknown> {
  const { appearanceSync: _own, ...synced } = settings;
  const changes: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(synced satisfies Synced)) {
    changes[PREFIX + key] = key === 'accentOverride' && value === null ? ARTWORK_ACCENT : value;
  }
  return changes;
}

/** True when the host store holds any appearance key. */
export const hasAppearance = (host: Record<string, unknown>): boolean =>
  Object.keys(host).some((key) => key.startsWith(PREFIX));

/** The settings the host store describes, on top of `current`; unreadable values are dropped. */
export function fromHost(host: Record<string, unknown>, current: ThemeSettings): ThemeSettings {
  const merged: Record<string, unknown> = { ...current };
  for (const [key, value] of Object.entries(host)) {
    if (!key.startsWith(PREFIX)) continue;
    const field = key.slice(PREFIX.length);
    merged[field] = field === 'accentOverride' && value === ARTWORK_ACCENT ? null : value;
  }
  merged.appearanceSync = current.appearanceSync;
  return parseSettings(merged);
}
