// What the mock extensions' manifests declare, as the engine reads it from a loaded package:
// a `configSchema` and an overlay pack's role. The overview carries neither, so they live here.

import type { ConfigSchema } from '../extension-types';

export type OverlayRole = 'emulator' | 'patch' | 'mod';

/** The schemas by extension id. Only `lapis-meta-steam` has settings. */
export const MOCK_CONFIG_SCHEMAS: Record<string, ConfigSchema> = {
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

/** Manifest stand-ins of the overlay packs: what a pack the registry omits (disabled) still says. */
export const MOCK_OVERLAY_ROLES: Record<string, { role: OverlayRole; emulates?: string }> = {
  'lapis-emu-steam': { role: 'emulator', emulates: 'steam' },
  'lapis-emu-epic': { role: 'emulator', emulates: 'epic' },
};

/** `?features=emuPrepare` makes the preview's emulator a pack that stages its own files. */
export function mockEmuPrepare(search?: string): boolean {
  const query = search ?? (typeof window === 'undefined' ? '' : window.location.search);
  return (new URLSearchParams(query).get('features') ?? '').split(',').includes('emuPrepare');
}
