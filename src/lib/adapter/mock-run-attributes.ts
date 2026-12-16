// The mock's run attributes: kept per running game, gone when the run ends.

import type { RunAttributesApi } from '../run-attributes-types';
import type { EngineError, EngineEvent, GameEntity } from '../types';

const KEY = /^[a-z][A-Za-z0-9.]{0,63}$/;
const MAX_VALUE_BYTES = 256;
const MAX_KEYS = 32;

const fail = (code: string, message: string, data?: unknown): never => {
  throw { code, message, ...(data === undefined ? {} : { data }) } satisfies EngineError;
};

export interface MockRunAttributes {
  api: RunAttributesApi;
  /** A run starts with these (only the keys that pass). */
  begin: (gameId: string, attributes?: Record<string, string>) => void;
  end: (gameId: string) => void;
}

export function createMockRunAttributes(host: {
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
}): MockRunAttributes {
  const runs = new Map<string, { runId: string; attributes: Map<string, string> }>();
  const live = (gameId: string) => {
    const { state } = host.game(gameId);
    // A game the sample library seeds as running has a run with no attributes.
    if (!runs.has(gameId) && (state === 'Running' || state === 'Suspended')) {
      runs.set(gameId, { runId: crypto.randomUUID(), attributes: new Map() });
    }
    return runs.get(gameId) ?? fail('game.notRunning', 'The game is not running.');
  };
  const wire = (attributes: Map<string, string>) => Object.fromEntries(attributes);

  return {
    begin: (gameId, attributes = {}) => {
      runs.set(gameId, { runId: crypto.randomUUID(), attributes: new Map(Object.entries(attributes)) });
    },
    end: (gameId) => void runs.delete(gameId),
    api: {
      runAttributes: async (gameId) => wire(live(gameId).attributes),
      setRunAttributes: async (gameId, changes) => {
        const run = live(gameId);
        const next = new Map(run.attributes);
        const bad: string[] = [];
        for (const [key, value] of Object.entries(changes)) {
          const valid = KEY.test(key) && (value === null || new TextEncoder().encode(value).length <= MAX_VALUE_BYTES);
          if (!valid) bad.push(`/${key.replace(/~/g, '~0').replace(/\//g, '~1')}`);
          else if (value === null) next.delete(key);
          else next.set(key, value);
        }
        if (next.size > MAX_KEYS) bad.push(...Object.keys(changes).map((key) => `/${key}`));
        if (bad.length > 0) fail('run.invalidAttribute', 'Those run attributes are not allowed.', { paths: bad });
        if (JSON.stringify(wire(next)) !== JSON.stringify(wire(run.attributes))) {
          run.attributes = next;
          host.emit({ type: 'runAttributesChanged', gameId, runId: run.runId, attributes: wire(next) });
        }
        return wire(next);
      },
    },
  };
}
