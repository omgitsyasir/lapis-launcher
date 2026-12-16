// A game's Discord overrides on top of the defaults. Pure; every function returns a new value.

import type { DiscordKey, DiscordOverrides, DiscordSettings } from './discord-types';

// A JSON copy, not structuredClone: values can be Svelte $state proxies, which cannot be cloned.
const copy = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

/** What the game uses: its own value, else the default. */
export function effectiveDiscord(defaults: DiscordSettings, overrides: DiscordOverrides): DiscordSettings {
  return copy({ ...defaults, ...overrides });
}

export const isOverridden = (overrides: DiscordOverrides, key: DiscordKey): boolean =>
  Object.hasOwn(overrides, key) && overrides[key] !== undefined;

export function setOverride<K extends DiscordKey>(
  overrides: DiscordOverrides,
  key: K,
  value: DiscordSettings[K],
): DiscordOverrides {
  return { ...overrides, [key]: copy(value) };
}

export function resetOverride(overrides: DiscordOverrides, key: DiscordKey): DiscordOverrides {
  const { [key]: _gone, ...rest } = overrides;
  return rest;
}

/** A copy with object keys in sorted order and undefined values dropped, so equal values stringify alike. */
function canonical(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(canonical);
  if (value === null || typeof value !== 'object') return value;
  return Object.fromEntries(
    Object.entries(value)
      .filter(([, inner]) => inner !== undefined)
      .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
      .map(([key, inner]) => [key, canonical(inner)]),
  );
}

/** Whether two sets of overrides say the same, whatever order the keys were added in. */
export const sameOverrides = (a: DiscordOverrides, b: DiscordOverrides): boolean =>
  JSON.stringify(canonical(a)) === JSON.stringify(canonical(b));

export const resetAll = (): DiscordOverrides => ({});

export const overrideCount = (overrides: DiscordOverrides): number =>
  Object.keys(overrides).filter((key) => isOverridden(overrides, key as DiscordKey)).length;
