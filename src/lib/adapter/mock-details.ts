// The user-details half of the mock engine: validation as the engine does it, kept in memory.

import { dumpUrl } from '../mock/library';
import { effectiveOf } from '../effective';
import { deriveSetup } from '../setup-logic';
import { checkTitle, checkUserDetails, normalizeDetails, problemText } from '../user-details-check';
import type { DetailsProblem } from '../user-details-check';
import type { ArtworkImage } from '../artwork-types';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import { defaultUserDetails } from '../user-types';
import type { MediaOverride, MediaOverrideInput, UserDetailsApi } from '../user-types';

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
  for (const slot of ['icon', 'cover', 'background'] as const) {
    const image: ArtworkImage | null = effective[slot];
    if (image?.localPath) image.remoteUrl = dumpUrl(image.localPath);
  }
  copy.effective = effective;
  return copy;
}

function resolveMedia(
  field: string,
  input: MediaOverrideInput | null,
  old: MediaOverride | null,
): MediaOverride | null {
  if (input === null) return null;
  if (input.kind === 'keep') return old;
  if (input.kind === 'url') return { kind: 'remote', url: input.url };
  // The mock keeps the picked path as it is.
  if (!input.source) fail('game.invalidDetails', `${field} can't be used: it is empty`);
  return { kind: 'local', path: input.source };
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
      const { icon, cover, background, ...rest } = input;
      const details = normalizeDetails(rest);
      const problem = checkUserDetails({ ...details, icon, cover, background });
      if (problem) refuse(problem);
      const old = target.user ?? defaultUserDetails();
      target.user = {
        ...details,
        icon: resolveMedia('icon', icon, old.icon),
        cover: resolveMedia('cover', cover, old.cover),
        background: resolveMedia('background', background, old.background),
      };
      return changed(target);
    },
    pickImageFile: async () => covers[picked++ % covers.length] ?? null,
    openMediaFolder: async () => {},
  };
}
