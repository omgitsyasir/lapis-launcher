// The player's own details (lapis-core beta.4: UserDetails, UserDetailsInput, EffectiveDetails).

import type { ArtworkImage, ArtworkScreenshot, ArtworkTrailer } from './artwork-types';
import type { GameEntity } from './types';

export type CompletionStatus =
  | 'notPlayed' | 'planned' | 'playing' | 'played' | 'beaten' | 'completed' | 'onHold' | 'abandoned';

export const COMPLETION_STATUSES: CompletionStatus[] = [
  'notPlayed', 'planned', 'playing', 'played', 'beaten', 'completed', 'onHold', 'abandoned',
];

export const COMPLETION_LABELS: Record<CompletionStatus, string> = {
  notPlayed: 'Not played',
  planned: 'Planned',
  playing: 'Playing',
  played: 'Played',
  beaten: 'Beaten',
  completed: 'Completed',
  onHold: 'On hold',
  abandoned: 'Abandoned',
};

export interface GameLink {
  label: string;
  url: string;
}

export type MediaOverride = { kind: 'local'; path: string } | { kind: 'remote'; url: string };
export type MediaOverrideInput =
  | { kind: 'file'; source: string }
  | { kind: 'url'; url: string }
  | { kind: 'keep' }
  /** Keep a copy the record names now, by its stored (media-root relative) path. */
  | { kind: 'stored'; path: string };

/** The player's list entries: a screenshot and its optional smaller preview. */
export interface ScreenshotOverride {
  full: MediaOverride;
  thumb: MediaOverride | null;
}
export interface TrailerOverride {
  name: string | null;
  poster: MediaOverride | null;
  webm: string | null;
  mp4: string | null;
  hls: string | null;
}
export interface ScreenshotInput {
  full: MediaOverrideInput;
  thumb?: MediaOverrideInput | null;
}
export interface TrailerInput {
  name?: string | null;
  poster?: MediaOverrideInput | null;
  webm?: string | null;
  mp4?: string | null;
  hls?: string | null;
}

/** The images the Edit dialog can change. */
export type MediaSlot = 'icon' | 'cover' | 'background' | 'logo';
/** Every media field of the details; these are sent as inputs, not as stored overrides. */
export type MediaKey = MediaSlot | 'screenshots' | 'trailers';

export interface UserDetails {
  sortTitle: string | null;
  /** YYYY-MM-DD */
  releasedOn: string | null;
  developers: string[] | null;
  publishers: string[] | null;
  genres: string[] | null;
  tags: string[] | null;
  completionStatus: CompletionStatus;
  description: string | null;
  links: GameLink[];
  hidden: boolean;
  favorite: boolean;
  playtimeSecondsOverride: number | null;
  playCountOverride: number | null;
  /** RFC 3339 */
  lastPlayedOverride: string | null;
  icon: MediaOverride | null;
  cover: MediaOverride | null;
  background: MediaOverride | null;
  logo: MediaOverride | null;
  /** `null` shows the provider's list; an array replaces it. */
  screenshots: ScreenshotOverride[] | null;
  trailers: TrailerOverride[] | null;
}

/** An omitted logo, screenshots or trailers field CLEARS that override. */
export type UserDetailsInput = Omit<UserDetails, MediaKey> & {
  icon: MediaOverrideInput | null;
  cover: MediaOverrideInput | null;
  background: MediaOverrideInput | null;
  logo: MediaOverrideInput | null;
  screenshots: ScreenshotInput[] | null;
  trailers: TrailerInput[] | null;
};

export interface EffectiveDetails {
  title: string;
  sortTitle: string;
  releasedOn: string | null;
  developers: string[];
  publishers: string[];
  genres: string[];
  tags: string[];
  description: string | null;
  completionStatus: CompletionStatus;
  hidden: boolean;
  favorite: boolean;
  playtimeSeconds: number;
  playCount: number;
  lastPlayed: string | null;
  icon: ArtworkImage | null;
  cover: ArtworkImage | null;
  background: ArtworkImage | null;
  logo: ArtworkImage | null;
  screenshots: ArtworkScreenshot[];
  trailers: ArtworkTrailer[];
}

// Limits from lapis-domain user_details_check.rs.
export const MAX_TITLE_CHARS = 512;
export const MAX_DESCRIPTION_CHARS = 65_536;
export const MAX_LIST_ITEMS = 128;
export const MAX_ITEM_CHARS = 200;
export const MAX_LINKS = 64;
export const MAX_LABEL_CHARS = 120;
export const MAX_URL_CHARS = 2048;
export const MAX_PLAYTIME_SECONDS = 3_153_600_000;
export const MAX_PLAY_COUNT = 1_000_000;
export const MAX_SCREENSHOTS = 64;
export const MAX_TRAILERS = 16;

export const defaultUserDetails = (): UserDetails => ({
  sortTitle: null,
  releasedOn: null,
  developers: null,
  publishers: null,
  genres: null,
  tags: null,
  completionStatus: 'notPlayed',
  description: null,
  links: [],
  hidden: false,
  favorite: false,
  playtimeSecondsOverride: null,
  playCountOverride: null,
  lastPlayedOverride: null,
  icon: null,
  cover: null,
  background: null,
  logo: null,
  screenshots: null,
  trailers: null,
});

export interface UserDetailsApi {
  setUserDetails(gameId: string, input: UserDetailsInput): Promise<GameEntity>;
  setTitle(gameId: string, title: string): Promise<GameEntity>;
  /** An image the person picked, or `null` if they cancelled. */
  pickImageFile(): Promise<string | null>;
  openMediaFolder(gameId: string): Promise<void>;
}
