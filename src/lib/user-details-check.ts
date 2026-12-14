// The engine's checks on user details, mirrored so the mock refuses what the engine would.
// Same field names and reason texts as lapis-domain user_details_check.rs.

import {
  MAX_DESCRIPTION_CHARS, MAX_ITEM_CHARS, MAX_LABEL_CHARS, MAX_LINKS, MAX_LIST_ITEMS,
  MAX_PLAYTIME_SECONDS, MAX_PLAY_COUNT, MAX_SCREENSHOTS, MAX_TITLE_CHARS, MAX_TRAILERS,
  MAX_URL_CHARS,
} from './user-types.ts';
import type { MediaKey, MediaOverrideInput, UserDetails, UserDetailsInput } from './user-types';

export interface DetailsProblem {
  field: string;
  reason: string;
}

export const problemText = (p: DetailsProblem): string => `${p.field} can't be used: ${p.reason}`;

const refuse = (field: string, reason: string): DetailsProblem => ({ field, reason });
const chars = (text: string): number => [...text].length;
// eslint-disable-next-line no-control-regex
const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;

function shortText(field: string, text: string, max: number): DetailsProblem | null {
  if (chars(text) > max) return refuse(field, 'it is too long');
  if (CONTROL.test(text)) return refuse(field, 'it has a control character');
  return null;
}

function urlShape(field: string, url: string, schemes: string[]): DetailsProblem | null {
  if (chars(url) > MAX_URL_CHARS) return refuse(field, 'it is too long');
  if (/[\s\u0000-\u001f\u007f-\u009f]/.test(url)) {
    return refuse(field, 'it has whitespace or a control character');
  }
  const lower = url.toLowerCase();
  const ok = schemes.some((scheme) => lower.startsWith(scheme) && lower.length > scheme.length);
  return ok ? null : refuse(field, "its scheme isn't allowed");
}

export const checkMediaUrl = (field: string, url: string): DetailsProblem | null =>
  urlShape(field, url, ['http://', 'https://']);

export function checkTitle(title: string): DetailsProblem | null {
  const text = title.trim();
  if (!text) return refuse('title', 'it is empty');
  return shortText('title', text, MAX_TITLE_CHARS);
}

function checkList(field: string, list: string[] | null): DetailsProblem | null {
  if (!list) return null;
  if (list.length > MAX_LIST_ITEMS) return refuse(field, 'it has too many items');
  for (const [i, item] of list.entries()) {
    const problem = shortText(`${field}[${i}]`, item, MAX_ITEM_CHARS);
    if (problem) return problem;
  }
  return null;
}

function trimList(list: string[] | null): string[] | null {
  if (!list) return null;
  const kept: string[] = [];
  for (const raw of list) {
    const item = raw.trim();
    if (item && !kept.some((known) => known.toLowerCase() === item.toLowerCase())) kept.push(item);
  }
  return kept;
}

const trimText = (text: string | null): string | null => text?.trim() || null;

export function normalizeDetails<T extends Omit<UserDetails, MediaKey>>(
  details: T,
): T {
  return {
    ...details,
    sortTitle: trimText(details.sortTitle),
    description: trimText(details.description),
    developers: trimList(details.developers),
    publishers: trimList(details.publishers),
    genres: trimList(details.genres),
    tags: trimList(details.tags),
    links: details.links.map((link) => ({ label: link.label.trim(), url: link.url.trim() })),
  };
}

function checkMediaInput(field: string, input: MediaOverrideInput | null): DetailsProblem | null {
  if (input?.kind === 'url') return checkMediaUrl(field, input.url);
  if (input?.kind === 'stored' && !input.path) return refuse(field, 'it is empty');
  return null;
}

/** The first problem in the player's screenshot and trailer lists. */
function checkMediaLists(details: UserDetailsInput): DetailsProblem | null {
  const shots = details.screenshots ?? [];
  if (shots.length > MAX_SCREENSHOTS) return refuse('screenshots', 'it has too many items');
  for (const [i, shot] of shots.entries()) {
    const problem =
      checkMediaInput(`screenshots[${i}].full`, shot.full) ??
      checkMediaInput(`screenshots[${i}].thumb`, shot.thumb ?? null);
    if (problem) return problem;
    if (shot.full.kind === 'keep') return refuse(`screenshots[${i}].full`, 'it cannot be kept');
  }
  const trailers = details.trailers ?? [];
  if (trailers.length > MAX_TRAILERS) return refuse('trailers', 'it has too many items');
  for (const [i, trailer] of trailers.entries()) {
    const problem = checkMediaInput(`trailers[${i}].poster`, trailer.poster ?? null);
    if (problem) return problem;
    for (const stream of ['webm', 'mp4', 'hls'] as const) {
      const url = trailer[stream];
      if (url) {
        const bad = checkMediaUrl(`trailers[${i}].${stream}`, url);
        if (bad) return bad;
      }
    }
  }
  return null;
}

/** The first problem in `details`, or `null`. `now` bounds the last-played override. */
export function checkUserDetails(
  details: UserDetailsInput,
  now: Date = new Date(),
): DetailsProblem | null {
  if (details.sortTitle !== null) {
    const problem = shortText('sortTitle', details.sortTitle, MAX_TITLE_CHARS);
    if (problem) return problem;
  }
  const text = details.description;
  if (text !== null) {
    if (chars(text) > MAX_DESCRIPTION_CHARS) return refuse('description', 'it is too long');
    // eslint-disable-next-line no-control-regex
    if (/[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f-\u009f]/.test(text)) {
      return refuse('description', 'it has a control character');
    }
  }
  for (const field of ['developers', 'publishers', 'genres', 'tags'] as const) {
    const problem = checkList(field, details[field]);
    if (problem) return problem;
  }
  if (details.links.length > MAX_LINKS) return refuse('links', 'it has too many items');
  for (const [i, link] of details.links.entries()) {
    const label = `links[${i}].label`;
    if (!link.label.trim()) return refuse(label, 'it is empty');
    const labelProblem = shortText(label, link.label, MAX_LABEL_CHARS);
    if (labelProblem) return labelProblem;
    const urlProblem = urlShape(`links[${i}].url`, link.url, ['http://', 'https://', 'file://']);
    if (urlProblem) return urlProblem;
  }
  if (details.releasedOn !== null) {
    const year = Number(details.releasedOn.slice(0, 4));
    if (!(year >= 1900 && year <= 2200)) return refuse('releasedOn', 'the year is out of range');
  }
  if (details.lastPlayedOverride !== null) {
    const at = Date.parse(details.lastPlayedOverride);
    if (!(at >= 0 && at <= now.getTime() + 86_400_000)) {
      return refuse('lastPlayedOverride', 'it is out of range');
    }
  }
  if ((details.playtimeSecondsOverride ?? 0) > MAX_PLAYTIME_SECONDS) {
    return refuse('playtimeSecondsOverride', 'it is too large');
  }
  if ((details.playCountOverride ?? 0) > MAX_PLAY_COUNT) {
    return refuse('playCountOverride', 'it is too large');
  }
  return (
    checkMediaInput('icon', details.icon) ??
    checkMediaInput('cover', details.cover) ??
    checkMediaInput('background', details.background) ??
    checkMediaInput('logo', details.logo) ??
    checkMediaLists(details)
  );
}
