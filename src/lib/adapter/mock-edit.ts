// The editing half of the mock engine: add, edit, refresh, and the provider key.

import type {
  AddGameInput, LaunchAction, LibraryEditApi, RefreshResult, SavePathRule,
} from '../edit-types';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import { withEffective } from './mock-details';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

const REFRESH_MS = 1500;
const PREVIEW_FOLDER = 'C:\\Games\\Preview Game';

interface Running {
  timer: ReturnType<typeof setTimeout>;
  reject: (error: EngineError) => void;
}

interface Host {
  games: () => GameEntity[];
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
}

const isAbsolute = (path: string) => /^([A-Za-z]:[\\/]|\/|\\\\)/.test(path);

export function createMockEdit({ games, game, emit }: Host): LibraryEditApi {
  const folders = new Map<string, string>();
  const running = new Map<string, Running>();
  let steamKey = false;

  const blank = (title: string, canonicalId: string): GameEntity => ({
    id: crypto.randomUUID(),
    canonicalId,
    title,
    state: 'Staged',
    stateDetail: null,
    installDir: null,
    installOrigin: 'Adopted',
    installSizeBytes: null,
    metadata: { description: null, shortDescription: null, developers: [], genres: [] },
    artwork: { images: [] },
    overlay: { layers: [] },
    actions: [],
    savePaths: [],
    playtime: { devices: {} },
    capabilities: { canPlay: false, canUninstall: true, canConfigureOverlay: false, setup: 'needsSetup' },
  });

  function checkActions(actions: LaunchAction[]): void {
    for (const action of actions) {
      if (!action.name?.trim()) fail('library.invalidAction', 'Every action needs a name.');
      if (!action.executable?.trim()) fail('library.invalidAction', 'Every action needs an executable.');
    }
  }

  function checkRules(rules: SavePathRule[]): void {
    for (const rule of rules) {
      if (!rule.path.trim()) fail('library.invalidSavePath', 'Every rule needs a path.');
      if (rule.include.some((item) => !item || /[/\\]|\{Store/.test(item))) {
        fail('library.invalidSavePath', 'Include patterns name files; they cannot contain / or \\.');
      }
    }
  }

  function changed(target: GameEntity): GameEntity {
    emit({ type: 'gameChanged', gameId: target.id });
    return withEffective(target);
  }

  return {
    pickFolder: async () => PREVIEW_FOLDER,
    addLocalGame: async (input: AddGameInput) => {
      const title = input.title.trim();
      const dir = input.installDir.trim();
      if (!title) fail('library.invalidTitle', 'Give the game a title.');
      if (!isAbsolute(dir) || dir.split(/[/\\]/).includes('..') || dir.includes('.lapis-staging')) {
        fail('game.invalidInstallDir', 'That folder cannot be used as an install folder.');
      }
      if ([...folders.values()].includes(dir)) fail('game.installDirTaken', 'Another game uses that folder.');
      const id = input.canonicalId?.trim() || `local:${title.toLowerCase().replace(/\W+/g, '-')}`;
      if (!/^[a-z0-9-]+:\S+$/i.test(id)) {
        fail('library.invalidCanonicalId', 'A store id looks like steam:1740300.');
      }
      if (games().some((item) => item.canonicalId === id)) fail('game.exists', 'That game is already in the library.');
      const added = blank(title, id);
      added.installDir = dir;
      games().push(added);
      folders.set(added.id, dir);
      emit({ type: 'gameStateChanged', gameId: added.id, state: 'Staged' });
      return structuredClone(added);
    },
    setGameActions: async (gameId, actions) => {
      const target = game(gameId);
      if (target.state === 'Running') fail('game.running', 'Close the game first.');
      checkActions(actions);
      target.actions = structuredClone(actions);
      if (actions.length && (target.state === 'Staged' || target.state === 'Broken')) {
        target.state = 'Installed';
        target.stateDetail = null;
        target.capabilities.canPlay = true;
        emit({ type: 'gameStateChanged', gameId, state: 'Installed' });
      }
      return changed(target);
    },
    setGameSavePaths: async (gameId, rules) => {
      const target = game(gameId);
      if (target.state === 'Running') fail('game.running', 'Close the game first.');
      checkRules(rules);
      target.savePaths = structuredClone(rules);
      return changed(target);
    },
    refreshMetadata: (gameId, replace) => {
      const target = game(gameId);
      if (running.has(gameId)) fail('metadata.busy', 'A refresh is already running.');
      if (!target.canonicalId.startsWith('steam:')) {
        const ns = target.canonicalId.split(':')[0];
        fail('metadata.noProvider', `No metadata provider is installed and enabled for ${ns}: ids.`);
      }
      return new Promise<RefreshResult>((resolve, reject) => {
        const timer = setTimeout(() => {
          running.delete(gameId);
          const meta = target.metadata;
          const fill = (current: string | null, next: string) => (replace || !current ? next : current);
          meta.description = fill(meta.description, 'Description from the preview provider.');
          meta.shortDescription = fill(meta.shortDescription, 'A short preview description.');
          resolve({ game: changed(target), provider: 'lapis-meta-steam', skipped: [] });
        }, REFRESH_MS);
        running.set(gameId, { timer, reject });
      });
    },
    cancelMetadataRefresh: async (gameId) => {
      const current = running.get(gameId);
      if (!current) return false;
      clearTimeout(current.timer);
      running.delete(gameId);
      current.reject({ code: 'metadata.cancelled', message: 'The refresh was cancelled.' });
      return true;
    },
    steamKeyStatus: async () => ({ configured: steamKey }),
    setSteamKey: async (key) => {
      const text = key.trim();
      if (text && !/^[0-9A-Fa-f]{32}$/.test(text)) {
        fail('providers.invalidKey', 'A Steam Web API key is 32 letters and digits (0-9, A-F).');
      }
      steamKey = text !== '';
      return { configured: steamKey };
    },
  };
}
