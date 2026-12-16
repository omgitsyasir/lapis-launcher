// The `configSchema` the mock `lapis-discord` declares: one property per Discord option, with
// no defaults, so an empty config means every default (the window fills them in).

import type { ConfigProperty, ConfigSchema } from '../extension-types';

const flag: ConfigProperty = { type: 'boolean' };
const choice = (...values: string[]): ConfigProperty => ({ type: 'string', enum: values });
const line: ConfigProperty = { type: 'object' };
// A whole number or null (never), which a single `type` cannot say: only the range is checked.
const minutes = (maximum: number): ConfigProperty => ({ minimum: 1, maximum });

/** `?discord=no-app-id` makes the mock report that no Discord application id is configured. */
export function mockDiscordProblems(): Record<string, { code: string; message: string }> {
  const asked = typeof window !== 'undefined' && new URLSearchParams(window.location.search).get('discord');
  return asked === 'no-app-id'
    ? { 'lapis-discord': { code: 'discord.application-id-missing', message: 'No Discord application id is set.' } }
    : {};
}

export const DISCORD_CONFIG_SCHEMA: ConfigSchema = {
  type: 'object',
  required: [],
  properties: {
    enabled: flag,
    privacy: choice('full', 'gameOnly', 'generic', 'off'),
    rules: { type: 'array' },
    hideAdult: flag,
    hideUnfocused: flag,
    idleHideMinutes: minutes(1440),
    memberList: choice('name', 'appName', 'line1', 'line2'),
    line1: line,
    line2: line,
    steamFields: choice('none', 'status', 'keys'),
    steamKeys: { type: 'array' },
    unresolved: choice('hide', 'fallback', 'raw'),
    fallbackText: { type: 'string', maxLength: 64 },
    achievementFlashSeconds: minutes(300),
    party: flag,
    timer: choice('session', 'none', 'total'),
    largeImage: choice('cover', 'hero', 'icon', 'logo'),
    smallImage: choice('lapis', 'platform', 'device', 'none'),
    smallImageText: { type: 'string', maxLength: 128 },
    largeImageText: { type: 'string', maxLength: 128 },
    clickable: choice('off', 'title', 'line2', 'art'),
    buttons: { type: 'array' },
    name: choice('game', 'lapis'),
    browsing: flag,
  },
};
