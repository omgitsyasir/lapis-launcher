// Reads a config object from the adapter: unknown keys and bad values are dropped, so a stale
// or hand-edited config never breaks the screen. Pure.

import { DEFAULT_DISCORD } from './discord-defaults.ts';
import { OPTIONS } from './discord-options.ts';
import type {
  ButtonChoice, DiscordOverrides, DiscordSettings, PrivacyRule, TextLine,
} from './discord-types';

type Check<T> = (value: unknown) => T | undefined;

const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

const oneOf = <T extends string>(...allowed: T[]): Check<T> =>
  (value) => (allowed.includes(value as T) ? (value as T) : undefined);

const bool: Check<boolean> = (value) => (typeof value === 'boolean' ? value : undefined);
const text = (max: number): Check<string> =>
  (value) => (typeof value === 'string' && [...value].length <= max ? value : undefined);
const minutes = (max: number): Check<number | null> => (value) => {
  if (value === null) return null;
  const ok = typeof value === 'number' && Number.isInteger(value) && value >= 1 && value <= max;
  return ok ? value : undefined;
};

const STEAM_KEY_MAX = 64;
// Read limits follow the `lapis-discord` schemas (templates and texts 512, rule value 128, minutes
// and seconds any whole number from 1), so a value the extension accepts is never dropped here.
// The inputs keep their tighter limits for what the launcher writes.
const TEXT_MAX = 512;
const WHOLE_MAX = Number.MAX_SAFE_INTEGER;
const APPLICATION_ID = /^(\d{17,20})?$/;
const PRIVACY = ['full', 'gameOnly', 'generic', 'off'] as const;
const PRESETS = ['title', 'status', 'achievements', 'playtime', 'none', 'custom'] as const;
const HTTPS = /^https:\/\/\S+/i;
const BUTTONS = ['none', 'store', 'website', 'pcgamingwiki', 'custom'] as const;

function rule(value: unknown): PrivacyRule | undefined {
  if (!isObject(value)) return undefined;
  const kind = oneOf('tag', 'collection')(value.kind);
  const privacy = oneOf(...PRIVACY)(value.privacy);
  const name = text(128)(value.value);
  return kind && privacy && name?.trim() ? { kind, value: name.trim(), privacy } : undefined;
}

function line(value: unknown): TextLine | undefined {
  if (!isObject(value)) return undefined;
  const preset = oneOf(...PRESETS)(value.preset);
  const template = value.template === undefined ? '' : text(TEXT_MAX)(value.template);
  return preset && template !== undefined ? { preset, template } : undefined;
}

function button(value: unknown): ButtonChoice | undefined {
  if (!isObject(value)) return undefined;
  const kind = oneOf(...BUTTONS)(value.kind);
  if (!kind) return undefined;
  if (kind !== 'custom') return { kind };
  const label = text(32)(value.label);
  const url = text(512)(value.url);
  return label !== undefined && url !== undefined && (url === '' || HTTPS.test(url)) ? { kind, label, url } : undefined;
}

const CHECKS: { [K in keyof DiscordSettings]: Check<DiscordSettings[K]> } = {
  enabled: bool,
  privacy: oneOf(...PRIVACY),
  rules: (value) => {
    if (!Array.isArray(value)) return undefined;
    return value.map(rule).filter((item): item is PrivacyRule => item !== undefined);
  },
  hideAdult: bool,
  hideUnfocused: bool,
  idleHideMinutes: minutes(WHOLE_MAX),
  memberList: oneOf('name', 'appName', 'line1', 'line2'),
  line1: line,
  line2: line,
  steamFields: oneOf('none', 'status', 'keys'),
  steamKeys: (value) =>
    Array.isArray(value)
      ? [...new Set(value.filter((item): item is string =>
        typeof item === 'string' && item.trim() !== '' && [...item].length <= STEAM_KEY_MAX))]
      : undefined,
  unresolved: oneOf('hide', 'fallback', 'raw'),
  fallbackText: text(TEXT_MAX),
  achievementFlashSeconds: minutes(WHOLE_MAX),
  party: bool,
  timer: oneOf('session', 'none', 'total'),
  largeImage: oneOf('cover', 'hero', 'icon', 'logo'),
  smallImage: oneOf('lapis', 'platform', 'device', 'none'),
  smallImageText: text(TEXT_MAX),
  largeImageText: text(TEXT_MAX),
  clickable: oneOf('off', 'title', 'line2', 'art'),
  buttons: (value) => {
    if (!Array.isArray(value)) return undefined;
    const [first, second] = [button(value[0]), button(value[1])];
    return [first ?? { kind: 'none' }, second ?? { kind: 'none' }];
  },
  name: oneOf('game', 'lapis'),
  applicationId: (value) => (typeof value === 'string' && APPLICATION_ID.test(value) ? value : undefined),
  browsing: bool,
};

function parseKeys(raw: unknown, perGame: boolean): DiscordOverrides {
  if (!isObject(raw)) return {};
  const found: Record<string, unknown> = {};
  for (const key of Object.keys(CHECKS) as (keyof DiscordSettings)[]) {
    if (!(key in raw)) continue;
    if (OPTIONS[key].only === (perGame ? 'defaults' : 'game')) continue;
    const checked = (CHECKS[key] as Check<unknown>)(raw[key]);
    if (checked !== undefined) found[key] = checked;
  }
  return found as DiscordOverrides;
}

/** A game's overrides: the valid keys, and only those a game can set (rules, hide adult and
 *  browsing belong to the defaults); the rest is dropped. */
export const parseDiscordOverrides = (raw: unknown): DiscordOverrides => parseKeys(raw, true);

/** Every option: what the object holds, the default for the rest. The application id is per
 *  game, so it is never read from the defaults. */
export function parseDiscordSettings(raw: unknown): DiscordSettings {
  return structuredClone({ ...DEFAULT_DISCORD, ...parseKeys(raw, false) });
}
