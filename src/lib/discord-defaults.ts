// Defaults of every Discord option (ROADMAP P8, the bracketed values).

import type { DiscordSettings } from './discord-types';

export const DEFAULT_DISCORD: DiscordSettings = {
  enabled: true,
  privacy: 'full',
  rules: [],
  hideAdult: false,
  hideUnfocused: false,
  idleHideMinutes: null,
  memberList: 'name',
  line1: { preset: 'status', template: '' },
  line2: { preset: 'none', template: '' },
  steamFields: 'status',
  steamKeys: [],
  unresolved: 'fallback',
  fallbackText: 'In game',
  achievementFlashSeconds: null,
  party: true,
  timer: 'session',
  largeImage: 'cover',
  smallImage: 'lapis',
  smallImageText: 'Lapis',
  largeImageText: '{title}',
  clickable: 'off',
  buttons: [{ kind: 'store' }, { kind: 'none' }],
  name: 'game',
  applicationId: '',
  browsing: false,
};

/** A fresh copy, so callers can edit it. */
export const defaultDiscord = (): DiscordSettings => structuredClone(DEFAULT_DISCORD);


/** What is stored as the extension's config: every option but the per-game application id. */
export function defaultsPayload(settings: DiscordSettings): Record<string, unknown> {
  const { applicationId: _perGame, ...config } = settings;
  return config;
}
