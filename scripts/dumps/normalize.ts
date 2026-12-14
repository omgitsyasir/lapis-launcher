// A pure mapping from one dump folder's contents to `GameDetails`.
// Asset paths come out relative to that folder.

import type {
  Achievement, AchievementTier, Dlc, GameArt, GameDetails, LogoPin, LogoPosition,
  Screenshot, Trailer,
} from '../../src/lib/media-types.ts';
import { launchProfiles, saveRules } from './normalize-launch.ts';
import { list, num, plainText, record, text, type Json } from './values.ts';

export interface Dump {
  appId: number;
  common: unknown;
  config: unknown;
  depots: unknown;
  ufs: unknown;
  extended: unknown;
  store: unknown;
  achievements: unknown;
  dlc: unknown;
  videos: unknown;
  /** Every file under `assets/`, as `assets/…` paths with forward slashes. */
  files: ReadonlySet<string>;
}

type Has = (path: unknown) => string | null;

const PINS: readonly LogoPin[] = [
  'BottomLeft', 'BottomCenter', 'CenterCenter', 'UpperCenter', 'UpperLeft',
];
const TIERS: readonly AchievementTier[] = ['common', 'uncommon', 'rare', 'ultra_rare'];
const DECK = { 1: 'unsupported', 2: 'playable', 3: 'verified' } as const;

function logoPosition(value: unknown): LogoPosition | null {
  const raw = record(value);
  const pinned = PINS.find((pin) => pin === raw.pinned_position);
  const width = num(raw.width_pct);
  const height = num(raw.height_pct);
  if (!pinned || width === null || height === null || width <= 0 || height <= 0) return null;
  return { pinned, widthPct: Math.min(100, width), heightPct: Math.min(100, height) };
}

function art(common: Json, has: Has): GameArt {
  const library = (name: string) => has(`assets/library/${name}`);
  return {
    cover: library('cover_600x900.jpg'),
    header: library('header.jpg'),
    hero: library('hero.jpg'),
    logo: library('logo.png'),
    icon: library('icon.ico'),
    logoPosition: logoPosition(record(common.library_assets).logo_position),
  };
}

function achievements(value: unknown, has: Has): Achievement[] {
  return list(value).flatMap((item) => {
    const id = text(item.apiName);
    if (!id) return [];
    return [
      {
        id,
        name: plainText(item.displayName) ?? id,
        description: plainText(item.description),
        hidden: item.hidden === true || text(item.hidden) === '1',
        percent: num(item.globalPercent),
        tier: TIERS.find((tier) => tier === item.rarityTier) ?? null,
        icon: has(item.localIcon),
        iconGray: has(item.localIconGray),
        unlocked: false,
      },
    ];
  });
}

function dlc(value: unknown, has: Has): Dlc[] {
  return list(value).flatMap((item) => {
    const appId = num(item.appId);
    const name = plainText(item.name);
    if (appId === null || !name) return [];
    return [
      {
        appId,
        name,
        description: plainText(item.shortDescription),
        releaseDate: text(record(item.releaseDate).date),
        header: has(item.localHeader),
      },
    ];
  });
}

function screenshots(files: ReadonlySet<string>): Screenshot[] {
  const full = /^assets\/screenshots\/ss_(\d+)_full\.jpg$/;
  return [...files]
    .flatMap((path) => {
      const index = full.exec(path)?.[1];
      if (index === undefined) return [];
      const thumb = `assets/screenshots/ss_${index}_thumb.jpg`;
      return [{ index: Number(index), full: path, thumb: files.has(thumb) ? thumb : path }];
    })
    .sort((a, b) => a.index - b.index)
    .map(({ thumb, full }) => ({ thumb, full }));
}

const https = (value: unknown): string | null => {
  const url = text(value);
  return url?.startsWith('https://') ? url : null;
};

function trailers(value: unknown, has: Has): Trailer[] {
  return list(value).map((item) => {
    const video = has(item.localVideo);
    const mp4 = video !== null && /\.mp4$/i.test(video);
    return {
      name: plainText(item.name) ?? 'Trailer',
      poster: has(item.localThumbnail),
      webm: mp4 ? null : video,
      mp4: mp4 ? video : null,
      hls: https(item.hls_h264),
    };
  });
}

const strings = (value: unknown): string[] =>
  (Array.isArray(value) ? value : [value]).flatMap((item) => plainText(item) ?? []);

const descriptions = (value: unknown): string[] =>
  list(value).flatMap((item) => plainText(item.description) ?? []);

export function normalize(dump: Dump): GameDetails {
  const common = record(dump.common);
  const store = record(dump.store);
  const extended = record(dump.extended);
  const has: Has = (path) => (typeof path === 'string' && dump.files.has(path) ? path : null);
  const title = text(store.name) ?? text(common.name) ?? `App ${dump.appId}`;
  const developers = strings(store.developers);
  const publishers = strings(store.publishers);
  const controller = text(store.controller_support) ?? text(common.controller_support);
  const deck = num(record(common.steam_deck_compatibility).category);
  const score = num(common.review_score);
  const metacritic = num(common.metacritic_score) ?? num(record(store.metacritic).score);
  const branches = record(record(dump.depots).branches);
  return {
    canonicalId: `steam:${dump.appId}`,
    art: art(common, has),
    shortDescription: plainText(store.short_description),
    about: plainText(store.about_the_game) ?? plainText(store.detailed_description),
    developers: developers.length ? developers : strings(extended.developer),
    publishers: publishers.length ? publishers : strings(extended.publisher),
    releaseDate: text(record(store.release_date).date),
    genres: descriptions(store.genres),
    features: [...new Set(descriptions(store.categories))],
    controllerSupport: controller === 'full' || controller === 'partial' ? controller : null,
    deck: deck === 1 || deck === 2 || deck === 3 ? DECK[deck] : null,
    buildId: text(record(branches.public).buildid),
    review:
      score !== null && score >= 1 && score <= 9
        ? { score, percent: num(common.review_percentage) }
        : null,
    metacritic: metacritic !== null && metacritic > 0 && metacritic <= 100 ? metacritic : null,
    screenshots: screenshots(dump.files),
    trailers: trailers(dump.videos, has),
    dlc: dlc(dump.dlc, has),
    achievements: achievements(dump.achievements, has),
    progress: 'unknown',
    launchProfiles: launchProfiles(dump.config, title),
    saveRules: saveRules(dump.ufs),
  };
}

/** The store's name for a game. */
export const titleOf = (dump: Dump): string =>
  text(record(dump.store).name) ?? text(record(dump.common).name) ?? `App ${dump.appId}`;
