// The user-details half of the mock engine: validation as the engine does it, kept in memory.

import { dumpUrl } from '../mock/library';
import { effectiveOf } from '../effective';
import { deriveSetup } from '../setup-logic';
import { checkTitle, checkUserDetails, normalizeDetails, problemText } from '../user-details-check';
import type { DetailsProblem } from '../user-details-check';
import type { ArtworkImage } from '../artwork-types';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import { defaultUserDetails } from '../user-types';
import type {
  MediaOverride, MediaOverrideInput, ScreenshotOverride, TrailerOverride, UserDetails,
  UserDetailsApi, UserDetailsInput,
} from '../user-types';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

const refuse = (problem: DetailsProblem): never => fail('game.invalidDetails', problemText(problem));

const covers = Object.values(
  import.meta.glob('../assets/covers/*.svg', { eager: true, query: '?url', import: 'default' }),
) as string[];

interface Host {
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
}

/** A copy of the game with `user` and `effective` filled in, as the beta.4 engine sends it. */
export function withEffective(game: GameEntity): GameEntity {
  const copy = structuredClone(game);
  copy.user ??= defaultUserDetails();
  copy.capabilities.setup = deriveSetup(copy);
  const effective = effectiveOf(copy);
  // A picked file is a path the window loads through the dump server (or as it is).
  const load = (image: ArtworkImage | null): void => {
    if (image?.localPath) image.remoteUrl = dumpUrl(image.localPath);
  };
  for (const slot of ['icon', 'cover', 'background', 'logo'] as const) load(effective[slot]);
  for (const shot of effective.screenshots) {
    load(shot.full);
    load(shot.thumb);
  }
  for (const trailer of effective.trailers) load(trailer.poster);
  copy.effective = effective;
  return copy;
}

/** Every stored copy the record names now: what a `stored` input may point at. */
function storedPaths(old: UserDetails): Set<string> {
  const media = [
    old.icon, old.cover, old.background, old.logo,
    ...(old.screenshots ?? []).flatMap((shot) => [shot.full, shot.thumb]),
    ...(old.trailers ?? []).map((trailer) => trailer.poster),
  ];
  return new Set(media.flatMap((item) => (item?.kind === 'local' ? [item.path] : [])));
}

function resolveMedia(
  field: string,
  input: MediaOverrideInput | null | undefined,
  old: MediaOverride | null,
  stored: Set<string>,
): MediaOverride | null {
  if (input === null || input === undefined) return null;
  if (input.kind === 'keep') return old;
  if (input.kind === 'url') return { kind: 'remote', url: input.url };
  if (input.kind === 'stored') {
    if (!stored.has(input.path)) fail('game.invalidDetails', `${field} can't be used: it names no stored copy`);
    return { kind: 'local', path: input.path };
  }
  // The mock keeps the picked path as it is.
  if (!input.source) fail('game.invalidDetails', `${field} can't be used: it is empty`);
  return { kind: 'local', path: input.source };
}

/** The player's lists from their inputs; an omitted list is cleared, as the engine does. */
function resolveLists(input: UserDetailsInput, stored: Set<string>) {
  const media = (field: string, item: MediaOverrideInput | null | undefined) =>
    resolveMedia(field, item, null, stored);
  const screenshots = input.screenshots?.map(
    (shot, i): ScreenshotOverride => ({
      full:
        media(`screenshots[${i}].full`, shot.full) ??
        fail('game.invalidDetails', `screenshots[${i}].full can't be used: it is empty`),
      thumb: media(`screenshots[${i}].thumb`, shot.thumb),
    }),
  );
  const trailers = input.trailers?.map(
    (trailer, i): TrailerOverride => ({
      name: trailer.name?.trim() || null,
      poster: media(`trailers[${i}].poster`, trailer.poster),
      webm: trailer.webm || null,
      mp4: trailer.mp4 || null,
      hls: trailer.hls || null,
    }),
  );
  return { screenshots: screenshots ?? null, trailers: trailers ?? null };
}

export function createMockDetails({ game, emit }: Host): UserDetailsApi {
  let picked = 0;
  const changed = (target: GameEntity): GameEntity => {
    emit({ type: 'gameChanged', gameId: target.id });
    return withEffective(target);
  };

  return {
    setTitle: async (gameId, title) => {
      const target = game(gameId);
      const problem = checkTitle(title);
      if (problem) refuse(problem);
      target.title = title.trim();
      return changed(target);
    },
    setUserDetails: async (gameId, input) => {
      const target = game(gameId);
      const { icon, cover, background, logo, screenshots, trailers, ...rest } = input;
      const details = normalizeDetails(rest);
      const problem = checkUserDetails({ ...details, icon, cover, background, logo, screenshots, trailers });
      if (problem) refuse(problem);
      const old = target.user ?? defaultUserDetails();
      const stored = storedPaths(old);
      target.user = {
        ...details,
        icon: resolveMedia('icon', icon, old.icon, stored),
        cover: resolveMedia('cover', cover, old.cover, stored),
        background: resolveMedia('background', background, old.background, stored),
        logo: resolveMedia('logo', logo, old.logo, stored),
        ...resolveLists(input, stored),
      };
      return changed(target);
    },
    pickImageFile: async () => covers[picked++ % covers.length] ?? null,
    openMediaFolder: async () => {},
  };
}
