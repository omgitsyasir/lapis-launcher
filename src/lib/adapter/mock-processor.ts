// The executable-processor half of the mock engine: settings and per-game choices kept in
// memory. Runs are instant and fixed; nothing is executed.

import { RERUN_OUTCOME, record } from '../mock/compat-fixtures.ts';
import { checkProcessorExe, checkToolList } from '../processor-logic.ts';
import { simulatedOutcome } from '../processor-sim.ts';
import type { GameProcessor, ProcessorApi, ProcessorSettings, ProcessorTool } from '../processor-types';
import type { EngineError, EngineEvent, GameEntity } from '../types';

function fail(code: string, message: string): never {
  throw { code, message } satisfies EngineError;
}

interface Host {
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
  /** A copy of the game as the window sees it. */
  show: (game: GameEntity) => GameEntity;
  /** The tools set up at the start; none by default. */
  tools?: ProcessorTool[];
  /** How long a re-run takes, in milliseconds; none by default. */
  runMs?: number;
}

const TOOL_ID = /^[a-z0-9]([a-z0-9._-]{0,62}[a-z0-9])?$/;
const off = (): GameProcessor => ({ enabled: false, toolId: null, exe: null, status: 'off', record: null });

export function createMockProcessor({ game, emit, show, tools = [], runMs = 0 }: Host): ProcessorApi {
  let settings: ProcessorSettings = { tools: structuredClone(tools) };
  const changed = (target: GameEntity): GameEntity => {
    emit({ type: 'gameChanged', gameId: target.id });
    return show(target);
  };
  const idle = (target: GameEntity): GameEntity => {
    if (target.state === 'Running' || target.state === 'Suspended') {
      fail('game.running', 'Close the game first.');
    }
    return target;
  };

  return {
    processorSettings: async () => structuredClone(settings),
    setProcessorSettings: async (next) => {
      const problem = checkToolList(next.tools);
      if (problem) fail('processor.invalidTool', problem);
      settings = structuredClone(next);
    },
    setGameProcessor: async (gameId, config) => {
      const target = idle(game(gameId));
      if (config.enabled && !settings.tools.some((tool) => tool.id === config.toolId)) {
        fail('processor.invalidConfig', 'Choose one of the tools you set up.');
      }
      const badExe = checkProcessorExe(config.exe);
      if (badExe) fail('processor.invalidConfig', badExe);
      const old = target.processor ?? off();
      const same = config.enabled && old.toolId === config.toolId && old.exe === config.exe;
      const kept = same ? old.record : null;
      target.processor = {
        enabled: config.enabled,
        toolId: config.toolId,
        exe: config.exe,
        status: !config.enabled ? 'off' : (kept?.status ?? 'pending'),
        record: kept,
      };
      return changed(target);
    },
    rerunProcessor: async (gameId) => {
      const target = idle(game(gameId));
      const toolId = target.processor?.toolId;
      if (!target.processor?.enabled || !toolId) {
        fail('processor.notConfigured', 'The processor is not set up for this game.');
      }
      if (!target.installDir) fail('game.notInstalled', 'The game is not installed here.');
      emit({ type: 'processorStarted', gameId: target.id, toolId, trigger: 'rerun' });
      if (runMs > 0) await new Promise((resolve) => setTimeout(resolve, runMs));
      const tool = settings.tools.find((entry) => entry.id === toolId);
      const actions = target.actions ?? [];
      const primary = (actions.find((action) => action.isPrimary && action.executable) ?? actions.find((action) => action.executable))
        ?.executable;
      const exeName = (target.processor.exe ?? primary ?? 'game.exe').split(/[/\\]/).pop() || 'game.exe';
      const outcome = RERUN_OUTCOME[target.id] ?? (tool ? simulatedOutcome(tool, exeName) : 'applied');
      const done = record(outcome, toolId, exeName);
      target.processor = { ...target.processor, status: done.status, record: done };
      emit({ type: 'processorFinished', gameId: target.id, record: structuredClone(done) });
      emit({ type: 'gameChanged', gameId: target.id });
      return structuredClone(done);
    },
    clearProcessorCache: async (gameId) => {
      const target = idle(game(gameId));
      const processor = target.processor ?? off();
      target.processor = { ...processor, record: null, status: processor.enabled ? 'pending' : 'off' };
      return changed(target);
    },
  };
}
