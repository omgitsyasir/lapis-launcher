// The game the preview is worked out for: real title, tags, art and links, with the parts only a
// running game knows (session time, status, party) as fixed illustrations. Pure.

import { effectiveOf } from './effective.ts';
import { userLoadable } from './image-url.ts';
import type { DiscordSample } from './discord-types';
import type { ArtworkImage } from './artwork-types';
import type { GameEntity } from './types';

const urlOf = (image: ArtworkImage | null | undefined): string | null =>
  userLoadable(image?.remoteUrl ?? null) ? (image?.remoteUrl ?? null) : null;

/** The status token the preview prefers when a game's table has it. */
export const STEAM_STATUS_TOKEN = '#Status_MainMenu';

/** A game with nothing to show, for an empty library. */
export const EXAMPLE_SAMPLE: DiscordSample = {
  title: 'Your game', tags: [], collections: [], coverUrl: null, heroUrl: null, iconUrl: null,
  logoUrl: null, storeUrl: 'https://example.com/store', websiteUrl: null, pcgwUrl: null,
  platform: 'Windows', device: 'Desktop', playtimeMinutes: 135, sessionSeconds: 754,
  achievements: { unlocked: 3, total: 20 }, status: 'In the main menu', steamFields: { level: '3' },
  party: { size: 2, max: 4 },
};

function linkFor(game: GameEntity, pattern: RegExp): string | null {
  const found = game.user?.links.find((link) => pattern.test(link.label) && /^https?:\/\//i.test(link.url));
  return found?.url ?? null;
}

export function sampleFromGame(game: GameEntity): DiscordSample {
  const eff = game.effective ?? effectiveOf(game);
  const steamApp = /^steam:(\d+)$/.exec(game.canonicalId)?.[1];
  return {
    ...EXAMPLE_SAMPLE,
    title: eff.title,
    tags: eff.tags,
    coverUrl: urlOf(eff.cover),
    heroUrl: urlOf(eff.background),
    iconUrl: urlOf(eff.icon),
    logoUrl: urlOf(eff.logo),
    storeUrl: linkFor(game, /store|steam|gog|epic/i)
      ?? (steamApp ? `https://store.steampowered.com/app/${steamApp}` : null),
    websiteUrl: linkFor(game, /web|site|home/i),
    pcgwUrl: linkFor(game, /pcgaming|pcgw/i)
      ?? (steamApp ? `https://www.pcgamingwiki.com/api/appid.php?appid=${steamApp}` : null),
    playtimeMinutes: Math.floor(eff.playtimeSeconds / 60),
  };
}

/** The sample with a status token the game's table really has (`steam_display`), so the preview
 *  shows how lapis-discord resolves it. Without a table the sample keeps its plain status, and no
 *  invented token is ever shown for a real game. */
export function withTableStatus(
  sample: DiscordSample,
  table: { format: string; tokens: Record<string, string> } | null,
): DiscordSample {
  if (!table || table.format !== 'steam-rich-presence') return sample;
  const keys = Object.keys(table.tokens).filter((key) => key.startsWith('#'));
  if (keys.length === 0) return sample;
  const status = keys.includes(STEAM_STATUS_TOKEN) ? STEAM_STATUS_TOKEN : keys.sort()[0];
  return { ...sample, status };
}
