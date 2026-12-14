// Pure rules behind the media carousel.

import type { GameDetails, Screenshot, Trailer } from './media-types';

export type MediaItem =
  | { key: string; kind: 'trailer'; trailer: Trailer }
  | { key: string; kind: 'screenshot'; shot: Screenshot };

/** Every trailer first, then the screenshots. */
export function mediaItems(details: Pick<GameDetails, 'trailers' | 'screenshots'>): MediaItem[] {
  return [
    ...details.trailers.map((trailer, i): MediaItem => ({ key: `trailer:${i}`, kind: 'trailer', trailer })),
    ...details.screenshots.map((shot, i): MediaItem => ({ key: `shot:${i}`, kind: 'screenshot', shot })),
  ];
}

export interface TrailerSource {
  src: string;
  type: string;
}

const isWeb = (src: string) => /^https?:\/\//i.test(src);

/**
 * Local files first. Anything remote (an http(s) webm or mp4, or the HLS stream) is only
 * offered when online trailers are on; HLS also needs a browser that plays it.
 */
export function trailerSources(
  trailer: Trailer,
  { online, canHls }: { online: boolean; canHls: boolean },
): TrailerSource[] {
  const sources: TrailerSource[] = [];
  const allowed = (src: string | null): src is string => !!src && (online || !isWeb(src));
  if (allowed(trailer.webm)) sources.push({ src: trailer.webm, type: 'video/webm' });
  if (allowed(trailer.mp4)) sources.push({ src: trailer.mp4, type: 'video/mp4' });
  if (trailer.hls && online && canHls) {
    sources.push({ src: trailer.hls, type: 'application/vnd.apple.mpegurl' });
  }
  return sources;
}

/** `index + delta`, wrapping around either end. */
export function step(index: number, delta: number, length: number): number {
  if (length <= 0) return 0;
  return (((index + delta) % length) + length) % length;
}

/** The next item after `from` that is not an unplayable trailer, or `from` if there is none. */
export function nextPlayable(items: MediaItem[], from: number, unplayable: ReadonlySet<string>): number {
  for (let offset = 1; offset < items.length; offset++) {
    const at = step(from, offset, items.length);
    const item = items[at]!;
    if (item.kind === 'screenshot' || !unplayable.has(item.key)) return at;
  }
  return from;
}
