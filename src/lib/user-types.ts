// The player's own details (lapis-core beta.4: UserDetails, UserDetailsInput, EffectiveDetails).

import type { ArtworkImage } from './artwork-types';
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
  | { kind: 'keep' };

export type MediaSlot = 'icon' | 'cover' | 'background';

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
}

export type UserDetailsInput = Omit<UserDetails, MediaSlot> & {
  icon: MediaOverrideInput | null;
  cover: MediaOverrideInput | null;
  background: MediaOverrideInput | null;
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
});

export interface UserDetailsApi {
  setUserDetails(gameId: string, input: UserDetailsInput): Promise<GameEntity>;
  setTitle(gameId: string, title: string): Promise<GameEntity>;
  /** An image the person picked, or `null` if they cancelled. */
  pickImageFile(): Promise<string | null>;
  openMediaFolder(gameId: string): Promise<void>;
}
