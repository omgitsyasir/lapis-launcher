// What the mock extensions' manifests declare, as the engine reads it from a loaded package:
// a `configSchema` and an overlay pack's role. The overview carries neither, so they live here.

import type { ConfigSchema } from '../extension-types';
import { DISCORD_CONFIG_SCHEMA } from './discord-config.ts';

export type OverlayRole = 'emulator' | 'patch' | 'mod';

/** The schemas by extension id. Only `lapis-meta-steam` and `lapis-discord` have settings. */
export const MOCK_CONFIG_SCHEMAS: Record<string, ConfigSchema> = {
  'lapis-discord': DISCORD_CONFIG_SCHEMA,
  'lapis-meta-steam': {
    type: 'object',
    required: [],
    properties: {
      webApiKey: {
        type: 'string',
        format: 'secret',
        title: 'Steam Web API key',
        description: 'Optional. Used to fetch achievements. Kept in the system keychain.',
        pattern: '^[0-9A-Fa-f]{32}$',
      },
      language: {
        type: 'string',
        title: 'Store language',
        description: 'The language of descriptions and names.',
        enum: ['en', 'de', 'fr'],
        default: 'en',
      },
      includeAdult: {
        type: 'boolean',
        title: 'Include adult titles',
        default: false,
      },
      maxResults: {
        type: 'integer',
        title: 'Search results',
        description: 'How many results a search lists.',
        minimum: 1,
        maximum: 50,
        default: 20,
      },
    },
  },
};

/** Manifest stand-ins of the overlay packs: what a pack the registry omits (disabled) still says.
 *  An emulator stages its own settings (`prepare`) unless it says `prepare: false`: the Epic one
 *  stands for an older release the launcher refuses with `emulator.packageTooOld`. */
export const MOCK_OVERLAY_ROLES: Record<string, { role: OverlayRole; emulates?: string; prepare?: boolean }> = {
  'lapis-emu-steam': { role: 'emulator', emulates: 'steam' },
  'lapis-emu-epic': { role: 'emulator', emulates: 'epic', prepare: false },
};

/** Whether the mock pack declares `overlay.prepare`: emulators do, unless the stand-in says not. */
export function mockEmuPrepare(id: string): boolean {
  const declared = MOCK_OVERLAY_ROLES[id];
  return declared?.role === 'emulator' && declared.prepare !== false;
}
