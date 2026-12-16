// Pure rules behind the "At a glance" card: which tiles and rows exist, and what they say.
// Anything without data is left out, never shown as a dash.

import { cloudTileValue, type CloudState } from './cloud-status.ts';
import { featureRows } from './compat-logic.ts';
import type { CompatProbe } from './compat-types.ts';
import { reviewLabel } from './format.ts';
import { uniqueLabels } from './labels.ts';
import type { GameDetails } from './media-types.ts';

export type TileKey = 'achievements' | 'cloud' | 'controller' | 'deck' | 'multiplayer' | 'presence';
export type TileTone = 'amber' | 'green' | 'blue' | 'teal' | 'violet' | 'pink';

export interface GlanceTile {
  key: TileKey;
  tone: TileTone;
  value: string;
  label: string;
  /** 0..1, only for achievements with a known progress. */
  progress?: number;
  /** Needs attention: the tile shows a warning icon. */
  alert?: boolean;
}

const CONTROLLER = { full: 'Full support', partial: 'Partial support' } as const;
const DECK = { verified: 'Verified', playable: 'Playable', unsupported: 'Unsupported' } as const;

/** "Co-op", "PvP" and "Multiplayer" from the store's feature and genre labels. */
export function multiplayerKinds(labels: readonly string[]): string[] {
  const text = labels.join('\n');
  const kinds: string[] = [];
  if (/co-?op/i.test(text)) kinds.push('Co-op');
  if (/pvp/i.test(text)) kinds.push('PvP');
  if (!kinds.length && /multi-?player/i.test(text)) kinds.push('Multiplayer');
  return kinds;
}

export interface TileInput {
  details: GameDetails | null;
  cloud: CloudState;
  probe: CompatProbe | null;
  /** The clock for "Synced 4 min ago"; defaults to now. */
  now?: number;
}

export function glanceTiles({ details, cloud, probe, now = Date.now() }: TileInput): GlanceTile[] {
  const tiles: GlanceTile[] = [];
  const list = details?.achievements ?? [];
  if (list.length) {
    if (details?.progress === 'unknown') {
      tiles.push({ key: 'achievements', tone: 'amber', value: String(list.length), label: 'Achievements' });
    } else {
      const done = list.filter((item) => item.unlocked).length;
      tiles.push({
        key: 'achievements', tone: 'amber', value: `${done} of ${list.length}`,
        label: 'Achievements', progress: done / list.length,
      });
    }
  }
  tiles.push({
    key: 'cloud',
    tone: cloud.kind === 'conflict' ? 'amber' : cloud.kind === 'syncing' ? 'blue' : 'green',
    value: cloudTileValue(cloud, now),
    label: 'Cloud saves',
    ...(cloud.kind === 'conflict' ? { alert: true } : {}),
  });
  if (details?.controllerSupport) {
    tiles.push({ key: 'controller', tone: 'blue', value: CONTROLLER[details.controllerSupport], label: 'Controller' });
  }
  if (details?.deck) {
    tiles.push({ key: 'deck', tone: 'teal', value: DECK[details.deck], label: 'Steam Deck' });
  }
  const kinds = multiplayerKinds([...(details?.features ?? []), ...(details?.genres ?? [])]);
  if (kinds.length) tiles.push({ key: 'multiplayer', tone: 'violet', value: kinds.join(' · '), label: 'Multiplayer' });
  const presence = featureRows(probe).find((row) => row.label === 'Rich Presence')?.ok === true
    || /rich presence/i.test((details?.features ?? []).join('\n'));
  if (presence) tiles.push({ key: 'presence', tone: 'pink', value: 'Supported', label: 'Rich presence' });
  return tiles;
}

export interface GlanceRow {
  label: string;
  value: string;
}

/** A plain ISO date reads as "14 Mar 2025" (a day, not a moment: no time zone shift); other text is kept. */
function released(text: string | null | undefined): string | null {
  if (!text) return null;
  const plain = /^\d{4}-\d{2}-\d{2}$/.test(text) && !Number.isNaN(Date.parse(text));
  return plain
    ? new Date(text).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' })
    : text;
}

export interface RowInput {
  developer: string;
  details: GameDetails | null;
}

/** Developer, publisher, released, build, review and Metacritic; rows with no value are dropped. */
export function glanceRows({ developer, details }: RowInput): GlanceRow[] {
  const review = details?.review ?? null;
  const reviewText = review ? reviewLabel(review.score) : null;
  const rows: [string, string | null | undefined][] = [
    ['Developer', developer || details?.developers.join(', ')],
    ['Publisher', details?.publishers.join(', ')],
    ['Released', released(details?.releaseDate)],
    ['Build', details?.buildId],
    ['Reviews', reviewText && `${reviewText}${review?.percent == null ? '' : ` · ${review.percent}%`}`],
    ['Metacritic', details?.metacritic == null ? null : String(details.metacritic)],
  ];
  return rows.flatMap(([label, value]) => (value ? [{ label, value }] : []));
}

/** Genres first, then features; one label each, whatever the case. */
export function glanceTags(genre: string, details: GameDetails | null): string[] {
  const genres = genre ? genre.split(', ') : (details?.genres ?? []);
  return uniqueLabels([...genres, ...(details?.features ?? [])]);
}

export interface TagSplit {
  shown: string[];
  rest: string[];
}

export function splitTags(tags: readonly string[], visible = 4): TagSplit {
  return { shown: tags.slice(0, visible), rest: tags.slice(visible) };
}

export interface GameLink {
  key: 'store' | 'website' | 'wiki';
  label: string;
  url: string;
}

/** Store and wiki pages are known for Steam games; the website comes from the store data. */
export function gameLinks(canonicalId: string, website: string | null | undefined): GameLink[] {
  const steamApp = /^steam:(\d+)$/.exec(canonicalId)?.[1];
  const links: GameLink[] = [];
  if (steamApp) {
    links.push({ key: 'store', label: 'Store page', url: `https://store.steampowered.com/app/${steamApp}` });
  }
  if (website && /^https?:\/\//i.test(website)) links.push({ key: 'website', label: 'Website', url: website });
  if (steamApp) {
    links.push({
      key: 'wiki', label: 'Wiki',
      url: `https://www.pcgamingwiki.com/api/appid.php?appid=${steamApp}`,
    });
  }
  return links;
}
