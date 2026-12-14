// The Edit Game draft: what it starts from, what changed, and what gets sent.
// Pure, so node --test can load it.

import type { LaunchAction, SavePathRule } from './edit-types';
import { scriptsDraftFrom, type ScriptsDraft } from './script-draft.ts';
import type { GameEntity } from './types';
import { defaultUserDetails } from './user-types.ts';
import { userMediaInputs } from './wire-map.ts';
import type { MediaOverrideInput, MediaSlot, UserDetails, UserDetailsInput } from './user-types';

export type MediaDraft =
  | { kind: 'keep' }
  | { kind: 'clear' }
  | { kind: 'file'; source: string; preview: string }
  | { kind: 'url'; url: string };

export type DraftDetails = Omit<UserDetails, MediaSlot>;
export type Part = 'title' | 'details' | 'actions' | 'saveRules' | 'scripts';
export type EditTab = 'general' | 'advanced' | 'media' | 'links' | 'install' | 'scripts';

export interface EditDraft {
  title: string;
  details: DraftDetails;
  media: Record<MediaSlot, MediaDraft>;
  actions: LaunchAction[];
  savePaths: SavePathRule[];
  scripts: ScriptsDraft;
}

export const MEDIA_SLOTS: MediaSlot[] = ['icon', 'cover', 'background'];

export function draftFrom(game: GameEntity): EditDraft {
  const { icon: _i, cover: _c, background: _b, ...details } = structuredClone(
    game.user ?? defaultUserDetails(),
  );
  return {
    title: game.title,
    details,
    media: { icon: { kind: 'keep' }, cover: { kind: 'keep' }, background: { kind: 'keep' } },
    actions: structuredClone(game.actions ?? []),
    savePaths: structuredClone(game.savePaths ?? []),
    scripts: scriptsDraftFrom(game.scripts),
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
 * override, so the ones the dialog cannot change are sent back as the record has them.
 */
export function buildUserDetailsInput(draft: EditDraft): UserDetailsInput {
  const { logo: _logo, screenshots: _shots, trailers: _trailers, ...rest } = structuredClone(
    draft.details,
  );
  return {
    ...rest,
    icon: mediaInput(draft.media.icon),
    cover: mediaInput(draft.media.cover),
    background: mediaInput(draft.media.background),
    logo: { kind: 'keep' },
    ...userMediaInputs(draft.details),
  };
}

const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);

export function dirtyParts(draft: EditDraft, original: EditDraft): Part[] {
  const parts: Part[] = [];
  if (draft.title !== original.title) parts.push('title');
  const mediaChanged = MEDIA_SLOTS.some((slot) => draft.media[slot].kind !== 'keep');
  if (mediaChanged || !same(draft.details, original.details)) parts.push('details');
  if (!same(draft.actions, original.actions)) parts.push('actions');
  if (!same(draft.savePaths, original.savePaths)) parts.push('saveRules');
  if (!same(draft.scripts, original.scripts)) parts.push('scripts');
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
