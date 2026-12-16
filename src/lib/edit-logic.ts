// The Edit Game draft: what it starts from, what changed, and what gets sent.
// Pure, so node --test can load it.

import { sameSources } from './achievement-source-logic.ts';
import type { AchievementSource } from './achievement-types';
import { sameConfigPaths } from './config-path-logic.ts';
import type { ConfigPathRule } from './config-path-types';
import { sameOverrides } from './discord-overrides.ts';
import type { DiscordOverrides } from './discord-types';
import { effectiveOf } from './effective.ts';
import { listInputs, listsFrom, type ListsDraft } from './media-edit.ts';
import type { LaunchAction, SavePathRule } from './edit-types';
import { scriptsDraftFrom, type ScriptsDraft } from './script-draft.ts';
import type { GameEntity } from './types';
import { defaultUserDetails } from './user-types.ts';
import type { MediaKey, MediaOverrideInput, MediaSlot, UserDetails, UserDetailsInput } from './user-types';

export type MediaDraft =
  | { kind: 'keep' }
  | { kind: 'clear' }
  | { kind: 'file'; source: string; preview: string }
  | { kind: 'url'; url: string };

export type DraftDetails = Omit<UserDetails, MediaKey>;
export type Part = 'title' | 'details' | 'actions' | 'saveRules' | 'scripts' | 'achievementSources' | 'configPaths' | 'discord';
export type EditTab = 'general' | 'advanced' | 'media' | 'links' | 'install' | 'scripts' | 'achievements' | 'configs' | 'discord';

export interface EditDraft {
  title: string;
  details: DraftDetails;
  media: Record<MediaSlot, MediaDraft>;
  /** The screenshot and trailer lists; `null` shows the provider's. */
  lists: ListsDraft;
  actions: LaunchAction[];
  savePaths: SavePathRule[];
  scripts: ScriptsDraft;
  achievementSources: AchievementSource[];
  configPaths: ConfigPathRule[];
  /** This game's Discord overrides; `null` while not loaded or when the feature is unavailable. */
  discord: DiscordOverrides | null;
}

export const MEDIA_SLOTS: MediaSlot[] = ['icon', 'cover', 'background', 'logo'];

export const keepMedia = (): Record<MediaSlot, MediaDraft> => ({
  icon: { kind: 'keep' }, cover: { kind: 'keep' }, background: { kind: 'keep' }, logo: { kind: 'keep' },
});

export function draftFrom(game: GameEntity): EditDraft {
  const user = structuredClone(game.user ?? defaultUserDetails());
  const {
    icon: _i, cover: _c, background: _b, logo: _l, screenshots: _s, trailers: _t, ...details
  } = user;
  return {
    title: game.title,
    details,
    media: keepMedia(),
    lists: listsFrom(user, game.effective ?? effectiveOf(game)),
    actions: structuredClone(game.actions ?? []),
    savePaths: structuredClone(game.savePaths ?? []),
    scripts: scriptsDraftFrom(game.scripts),
    achievementSources: structuredClone(game.achievementSources ?? []),
    configPaths: structuredClone(game.configPaths ?? []),
    discord: null,
  };
}

function mediaInput(media: MediaDraft): MediaOverrideInput | null {
  switch (media.kind) {
    case 'keep': return { kind: 'keep' };
    case 'clear': return null;
    case 'file': return { kind: 'file', source: media.source };
    case 'url': return { kind: 'url', url: media.url };
  }
}

/**
 * What `setUserDetails` gets. An omitted logo, screenshots or trailers field clears that
 * override, so an untouched one is sent back as the record has it (`keep`, or the lists as
 * stored paths and addresses).
 */
export function buildUserDetailsInput(draft: EditDraft): UserDetailsInput {
  return {
    ...structuredClone(draft.details),
    icon: mediaInput(draft.media.icon),
    cover: mediaInput(draft.media.cover),
    background: mediaInput(draft.media.background),
    logo: mediaInput(draft.media.logo),
    ...listInputs(draft.lists),
  };
}

const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);

export function dirtyParts(draft: EditDraft, original: EditDraft): Part[] {
  const parts: Part[] = [];
  if (draft.title !== original.title) parts.push('title');
  const mediaChanged = MEDIA_SLOTS.some((slot) => draft.media[slot].kind !== 'keep');
  if (mediaChanged || !same(draft.details, original.details) || !same(draft.lists, original.lists)) {
    parts.push('details');
  }
  if (!same(draft.actions, original.actions)) parts.push('actions');
  if (!same(draft.savePaths, original.savePaths)) parts.push('saveRules');
  if (!same(draft.scripts, original.scripts)) parts.push('scripts');
  if (!sameSources(draft.achievementSources, original.achievementSources)) {
    parts.push('achievementSources');
  }
  if (!sameConfigPaths(draft.configPaths, original.configPaths)) parts.push('configPaths');
  if (draft.discord !== null && !sameOverrides(draft.discord, original.discord ?? {})) parts.push('discord');
  return parts;
}

type Resettable = 'sortTitle' | 'releasedOn' | 'developers' | 'publishers' | 'genres' | 'tags'
  | 'description' | 'playtimeSecondsOverride' | 'playCountOverride' | 'lastPlayedOverride';

/** The draft with one override taken away, so the provider's value shows again. */
export function resetField(draft: EditDraft, key: Resettable): EditDraft {
  return { ...draft, details: { ...draft.details, [key]: null } };
}

/** The tab holding the field an engine message names (`links[2].url can't be used: …`). */
export function tabForError(message: string): EditTab {
  const field = /^[A-Za-z]+/.exec(message.trim())?.[0] ?? '';
  if (field === 'links') return 'links';
  if (['icon', 'cover', 'background', 'logo', 'screenshots', 'trailers'].includes(field)) {
    return 'media';
  }
  if (/^(playtime|playCount|lastPlayed)/.test(field) || field === 'hidden' || field === 'favorite') {
    return 'advanced';
  }
  return 'general';
}
