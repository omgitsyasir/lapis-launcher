// The api calls behind the wizard's steps, each returning plain results for the store to keep.

import { api, toEngineError } from '../api';
import type { ApplyPlan } from '../auto-detect';
import type { CompatProbe, SaveSuggestions } from '../compat-types';

export const message = (caught: unknown): string => {
  const failed = toEngineError(caught);
  return `${failed.message} (${failed.code})`;
};

/** A game already in the library is rescanned; any failure falls back to probing the folder. */
export async function scanFolder(
  gameId: string | null,
  dir: string,
): Promise<{ probe: CompatProbe | null; problem: string | null }> {
  let problem: string | null = null;
  if (gameId) {
    try {
      return { probe: await api.rescanGame(gameId), problem: null };
    } catch (first) {
      problem = message(first);
    }
  }
  if (!dir) return { probe: null, problem };
  try {
    return { probe: await api.probeFolder(dir), problem: null };
  } catch (second) {
    return { probe: null, problem: message(second) };
  }
}

export async function loadSuggestions(
  gameId: string,
): Promise<{ suggestions: SaveSuggestions | null; problem: string | null }> {
  try {
    return { suggestions: await api.suggestSavePaths(gameId), problem: null };
  } catch (caught) {
    return { suggestions: null, problem: message(caught) };
  }
}

/** Writes what changed. On failure the message names what was already written. */
export async function writePlan(
  gameId: string,
  plan: ApplyPlan,
): Promise<{ error: string | null; wrote: boolean }> {
  const done: string[] = [];
  try {
    if (plan.actions) await api.setGameActions(gameId, plan.actions);
    if (plan.actions) done.push('Play action');
    if (plan.savePaths) await api.setGameSavePaths(gameId, plan.savePaths);
    if (plan.savePaths) done.push('save locations');
    if (plan.achievementSources) await api.setAchievementSources(gameId, plan.achievementSources);
    if (plan.achievementSources) done.push('achievement sources');
    if (plan.configPaths) await api.setConfigPaths(gameId, plan.configPaths);
    if (plan.configPaths) done.push('config paths');
    if (plan.processor) await api.setGameProcessor(gameId, plan.processor);
  } catch (caught) {
    const already = done.length ? ` Already applied: ${done.join(', ')}.` : '';
    return { error: `${message(caught)}${already}`, wrote: done.length > 0 };
  }
  return { error: null, wrote: done.length > 0 };
}
