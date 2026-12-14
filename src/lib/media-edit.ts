// The Edit Game screenshot and trailer lists: drafts, conversion to inputs, checks.
// Pure, so node --test can load it.

import type { ArtworkImage } from './artwork-types';
import { checkMediaUrl } from './user-details-check.ts';
import { MAX_SCREENSHOTS, MAX_TRAILERS } from './user-types.ts';
import type {
  EffectiveDetails, MediaOverrideInput, ScreenshotInput, TrailerInput, UserDetails,
} from './user-types';
import { userMediaInputs } from './wire-map.ts';

export interface ShotDraft {
  full: MediaOverrideInput;
  thumb: MediaOverrideInput | null;
  /** A URL the window can show; never sent. */
  preview: string | null;
}

export interface TrailerDraft {
  name: string;
  poster: MediaOverrideInput | null;
  posterPreview: string | null;
  webm: string;
  mp4: string;
  hls: string;
}

/** `null` means no override: the provider's list shows. */
export interface ListsDraft {
  screenshots: ShotDraft[] | null;
  trailers: TrailerDraft[] | null;
}

type Shown = Pick<EffectiveDetails, 'screenshots' | 'trailers'>;

const WEB = /^https?:\/\//i;

export function listsFrom(user: Pick<UserDetails, 'screenshots' | 'trailers'>, effective: Shown): ListsDraft {
  const inputs = userMediaInputs(user);
  return {
    screenshots:
      inputs.screenshots?.map((shot, i) => {
        const shown = effective.screenshots[i];
        return {
          full: shot.full,
          thumb: shot.thumb ?? null,
          preview: shown?.thumb?.remoteUrl ?? shown?.full.remoteUrl ?? null,
        };
      }) ?? null,
    trailers:
      inputs.trailers?.map((trailer, i) => ({
        name: trailer.name ?? '',
        poster: trailer.poster ?? null,
        posterPreview: effective.trailers[i]?.poster?.remoteUrl ?? null,
        webm: trailer.webm ?? '',
        mp4: trailer.mp4 ?? '',
        hls: trailer.hls ?? '',
      })) ?? null,
  };
}

/** What an image shows now, as an override: its local file, else its web address. */
function asInput(image: ArtworkImage | null | undefined): MediaOverrideInput | null {
  if (!image) return null;
  if (image.localPath) return { kind: 'file', source: image.localPath };
  if (image.remoteUrl && WEB.test(image.remoteUrl)) return { kind: 'url', url: image.remoteUrl };
  return null;
}

export interface Customized<T> {
  list: T[];
  /** Items that could not be kept (no file and no web address). */
  dropped: number;
}

/** Starts an override from what shows now. */
export function customize(effective: Shown): {
  screenshots: Customized<ShotDraft>;
  trailers: Customized<TrailerDraft>;
} {
  const shots: ShotDraft[] = [];
  let droppedShots = Math.max(0, effective.screenshots.length - MAX_SCREENSHOTS);
  for (const shown of effective.screenshots.slice(0, MAX_SCREENSHOTS)) {
    const full = asInput(shown.full);
    if (!full) {
      droppedShots += 1;
      continue;
    }
    shots.push({
      full,
      thumb: asInput(shown.thumb),
      preview: shown.thumb?.remoteUrl ?? shown.full.remoteUrl,
    });
  }
  const trailers: TrailerDraft[] = effective.trailers.slice(0, MAX_TRAILERS).map((trailer) => ({
    name: trailer.name ?? '',
    poster: asInput(trailer.poster),
    posterPreview: trailer.poster?.remoteUrl ?? null,
    webm: trailer.webm ?? '',
    mp4: trailer.mp4 ?? '',
    hls: trailer.hls ?? '',
  }));
  return {
    screenshots: { list: shots, dropped: droppedShots },
    trailers: { list: trailers, dropped: Math.max(0, effective.trailers.length - MAX_TRAILERS) },
  };
}

const blank = (text: string): string | null => text.trim() || null;

export function listInputs(lists: ListsDraft): {
  screenshots: ScreenshotInput[] | null;
  trailers: TrailerInput[] | null;
} {
  return {
    screenshots: lists.screenshots?.map((shot) => ({ full: shot.full, thumb: shot.thumb })) ?? null,
    trailers:
      lists.trailers?.map((trailer) => ({
        name: blank(trailer.name),
        poster: trailer.poster,
        webm: blank(trailer.webm),
        mp4: blank(trailer.mp4),
        hls: blank(trailer.hls),
      })) ?? null,
  };
}

export function moveItem<T>(list: T[], index: number, delta: -1 | 1): T[] {
  const target = index + delta;
  const next = [...list];
  if (index < 0 || index >= list.length || target < 0 || target >= list.length) return next;
  [next[index], next[target]] = [next[target]!, next[index]!];
  return next;
}

export const removeItem = <T>(list: T[], index: number): T[] => list.filter((_, i) => i !== index);

export const canAdd = (list: unknown[] | null, max: number): boolean => (list?.length ?? 0) < max;
export const canAddShot = (list: ShotDraft[] | null): boolean => canAdd(list, MAX_SCREENSHOTS);
export const canAddTrailer = (list: TrailerDraft[] | null): boolean => canAdd(list, MAX_TRAILERS);

export const blankTrailer = (): TrailerDraft => ({
  name: '', poster: null, posterPreview: null, webm: '', mp4: '', hls: '',
});

const SENTENCES: Record<string, string> = {
  "its scheme isn't allowed": 'Use an http(s) address',
  'it is too long': 'The address is too long',
  'it has whitespace or a control character': 'The address has a space or control character',
};

function urlProblem(input: MediaOverrideInput | null): string | null {
  if (input?.kind !== 'url') return null;
  const found = checkMediaUrl('url', input.url.trim());
  return found ? (SENTENCES[found.reason] ?? 'That address cannot be used') : null;
}

export const shotProblem = (draft: ShotDraft): string | null =>
  urlProblem(draft.full) ?? urlProblem(draft.thumb);

export function trailerProblem(draft: TrailerDraft): string | null {
  const streams = [draft.webm, draft.mp4, draft.hls].map((text) => text.trim());
  if (streams.every((text) => !text)) return 'Add at least one stream (WebM, MP4 or HLS)';
  for (const stream of streams) {
    if (!stream) continue;
    const found = urlProblem({ kind: 'url', url: stream });
    if (found) return found;
  }
  return urlProblem(draft.poster);
}

export interface ListProblem {
  list: 'screenshots' | 'trailers';
  index: number;
  message: string;
}

export function listProblems(lists: ListsDraft): ListProblem | null {
  for (const [index, shot] of (lists.screenshots ?? []).entries()) {
    const message = shotProblem(shot);
    if (message) return { list: 'screenshots', index, message };
  }
  for (const [index, trailer] of (lists.trailers ?? []).entries()) {
    const message = trailerProblem(trailer);
    if (message) return { list: 'trailers', index, message };
  }
  return null;
}
