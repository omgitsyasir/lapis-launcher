// Store data for four sample games, built from local files only: nothing here is remote.

import type { Dlc, GameDetails, Screenshot, Trailer } from '../media-types';
import type { GameEntity } from '../types';

const files = import.meta.glob('../assets/media/**/*', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>;

const url = (slug: string, file: string): string => files[`../assets/media/${slug}/${file}`] ?? '';

interface Sample {
  shortDescription: string;
  about: string;
  developers: string[];
  publishers: string[];
  releaseDate: string;
  genres: string[];
  features: string[];
  /** A trailer file that is not a video, to show the fallback; null for no trailer. */
  trailer: string | null;
  website?: string;
  dlc?: Dlc[];
}

const SAMPLES: Record<string, Sample> = {
  'ember-vault': {
    shortDescription: 'Descend a furnace city and bargain with the things that keep it lit.',
    about:
      'Ember Vault is a dark action RPG set in a city built around a single furnace.\n\nTrade favours with the embers that live in the walls, forge gear from what you carry back up, and decide who gets to keep the light.',
    developers: ['Kiln & Co'], publishers: ['Kiln & Co'], releaseDate: '2025-03-14',
    genres: ['Action', 'RPG'], features: ['Single-player', 'Controller support', 'Achievements'],
    trailer: 'broken.webm', website: 'https://example.com/ember-vault',
    // Headers are small local title-free images: the preview loads no remote media.
    dlc: [
      { appId: 2100001, name: 'Cinder Crown', description: 'A crown that burns cold, and the quest to earn it.', releaseDate: '2025-06-10', header: url('ember-vault', 'dlc-1.svg') },
      { appId: 2100002, name: 'Ashen Armoury', description: 'Twelve weapons forged from the furnace slag.', releaseDate: '2025-08-21', header: url('ember-vault', 'dlc-2.svg') },
      { appId: 2100003, name: 'Furnace Chronicles', description: 'A bound lore book for the curious.', releaseDate: '2025-09-30', header: url('ember-vault', 'dlc-3.svg') },
      { appId: 2100004, name: 'Soundtrack Edition', description: 'The score, and the demos behind it.', releaseDate: '2025-03-14', header: url('ember-vault', 'dlc-4.svg') },
    ],
  },
  tidewake: {
    shortDescription: 'Chart drowned districts from a boat that remembers its old crew.',
    about: 'Sail a flooded metropolis, salvage what the tide uncovers and piece together who the boat once carried.',
    developers: ['Saltline'], publishers: ['Saltline'], releaseDate: '2024-09-02',
    genres: ['Exploration', 'Adventure'], features: ['Single-player'], trailer: null,
  },
  'rosewire-arena': {
    shortDescription: 'Stage duels with puppet champions strung on living wire.',
    about: 'A fighting game of strings and stagecraft. Train a troupe, take the arena and cut your rivals loose.',
    developers: ['Bright Fuse'], publishers: ['Bright Fuse'], releaseDate: '2023-11-20',
    genres: ['Fighting'], features: ['Multi-player', 'Online PvP', 'Controller support'], trailer: null,
  },
  'neon-courier': {
    shortDescription: 'Deliver contraband across a rain-slick ring road on two wheels.',
    about: 'Race the ring road at night, one package at a time, and keep ahead of whoever is following the glow.',
    developers: ['Latchkey'], publishers: ['Latchkey Interactive'], releaseDate: '2026-02-06',
    genres: ['Racing', 'Arcade'], features: ['Single-player', 'Multi-player'], trailer: 'broken.webm',
  },
};

function build(canonicalId: string, slug: string, sample: Sample): GameDetails {
  const screenshots: Screenshot[] = [1, 2, 3, 4].map((n) => {
    const file = url(slug, `shot-${n}.svg`);
    return { thumb: file, full: file };
  });
  const trailers: Trailer[] = sample.trailer
    ? [{ name: 'Announcement trailer', poster: url(slug, 'poster.svg'), webm: url(slug, sample.trailer), mp4: null, hls: null }]
    : [];
  return {
    canonicalId,
    art: { cover: null, header: null, hero: null, logo: url(slug, 'logo.svg'), icon: null, logoPosition: null },
    shortDescription: sample.shortDescription,
    about: sample.about,
    developers: sample.developers,
    publishers: sample.publishers,
    releaseDate: sample.releaseDate,
    website: sample.website ?? null,
    genres: sample.genres,
    features: sample.features,
    controllerSupport: null,
    deck: null,
    buildId: null,
    review: null,
    metacritic: null,
    screenshots,
    trailers,
    dlc: sample.dlc ?? [],
    achievements: [],
    progress: 'unknown',
    launchProfiles: [],
    saveRules: [],
  };
}

/** Details for the sample games that have art, keyed by canonical id. */
export function sampleDetails(games: GameEntity[]): Map<string, GameDetails> {
  const found = new Map<string, GameDetails>();
  for (const game of games) {
    const sample = SAMPLES[game.id];
    if (sample) found.set(game.canonicalId, build(game.canonicalId, game.id, sample));
  }
  return found;
}
