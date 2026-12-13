// Small rules for linking a game to a Steam search result. Pure, so node --test loads it.

import type { Candidate } from './search-types';

/** Why this candidate cannot be picked for the game, or null. */
export const pickBlock = (candidate: Candidate, gameId: string): string | null =>
  candidate.inLibrary !== null && candidate.inLibrary !== gameId ? 'Already in your library' : null;

export const isLinkedToSteam = (canonicalId: string): boolean => canonicalId.startsWith('steam:');

export const candidateLabel = (candidate: Candidate): string =>
  candidate.releaseYear === null ? candidate.title : `${candidate.title} (${candidate.releaseYear})`;
