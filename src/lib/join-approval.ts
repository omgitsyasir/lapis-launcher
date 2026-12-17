// The approve-join prompt on a ready device: what each refusal says and whether it ends the
// request. Core counts the wrong codes (`join.codeMismatch`, then `join.cancelled`), so the
// launcher keeps no counter.

import { countdown } from './join-code.ts';
import type { JoinRequestSummary } from './user-identity-types';

export interface ApproveFailure {
  message: string;
  /** The request is over: close the dialog and drop the request. */
  ends: boolean;
}

/** "Steam Deck (SteamOS)". */
export const requesterLabel = (request: Pick<JoinRequestSummary, 'name' | 'os'>): string =>
  request.os ? `${request.name} (${request.os})` : request.name;

/** What an `approveJoin` error says, from its code and the name of the asking device. */
export function approveFailure(error: { code: string; message: string }, name: string): ApproveFailure {
  switch (error.code) {
    case 'join.codeMismatch':
      return { message: `That code doesn't match the one on ${name}.`, ends: false };
    case 'join.cancelled':
      return { message: `This request was cancelled. Start again on ${name}.`, ends: true };
    case 'join.stale':
      return { message: 'This request has already expired, been used, or been declined.', ends: true };
    case 'identity.joinExpired':
      return { message: 'This request expired.', ends: true };
    case 'identity.none':
      return { message: 'Set up your identity first.', ends: true };
    default:
      return { message: error.message, ends: false };
  }
}

export const msLeft = (request: Pick<JoinRequestSummary, 'expiresAtMs'>, now: number): number =>
  request.expiresAtMs - now;

export const isExpired = (request: Pick<JoinRequestSummary, 'expiresAtMs'>, now: number): boolean =>
  msLeft(request, now) <= 0;

export const timeLeftText = (request: Pick<JoinRequestSummary, 'expiresAtMs'>, now: number): string =>
  countdown(msLeft(request, now));

/** The open requests that have not run out, soonest to expire first. */
export const openRequests = (requests: JoinRequestSummary[], now: number): JoinRequestSummary[] =>
  requests.filter((request) => !isExpired(request, now)).sort((a, b) => a.expiresAtMs - b.expiresAtMs);
