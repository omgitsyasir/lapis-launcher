import { api, toEngineError } from '../api';
import { buildUserDetailsInput, dirtyParts, type EditDraft, type Part } from '../edit-logic';
import { scriptsFromDraft } from '../script-draft';
import type { EngineError } from '../types';
import { activity } from './activity.svelte';
import { invalidSettingFields } from '../discord-errors';
import { DISCORD_ID } from './discord.svelte';
import { library } from './library.svelte';

export interface PartResult {
  part: Part;
  ok: boolean;
  error?: EngineError;
}

export const PART_LABELS: Record<Part, string> = {
  title: 'Title',
  details: 'Details',
  actions: 'Launch actions',
  saveRules: 'Save rules',
  scripts: 'Scripts',
  achievementSources: 'Achievement sources',
  configPaths: 'Config files',
  discord: 'Discord settings',
};

/** A refused Discord setting says which fields it means (`data.paths` of the engine's error). */
function withFields(error: EngineError): EngineError {
  const fields = invalidSettingFields(error);
  return fields.length ? { ...error, message: `${error.message} Check: ${fields.join(', ')}.` } : error;
}

class GameEditStore {
  /** The game whose dialog is open. */
  openId = $state<string | null>(null);

  open(id: string): void {
    this.openId = id;
  }

  close(): void {
    this.openId = null;
  }

  /** Saves each changed part on its own, in order; a failed part does not stop the rest. */
  async save(gameId: string, draft: EditDraft, original: EditDraft): Promise<PartResult[]> {
    const calls: Record<Part, () => Promise<unknown>> = {
      title: () => api.setTitle(gameId, draft.title),
      details: () => api.setUserDetails(gameId, buildUserDetailsInput(draft)),
      actions: () => api.setGameActions(gameId, draft.actions),
      saveRules: () => api.setGameSavePaths(gameId, draft.savePaths),
      scripts: () => api.setGameScripts(gameId, scriptsFromDraft(draft.scripts)),
      achievementSources: () => api.setAchievementSources(gameId, draft.achievementSources),
      configPaths: () => api.setConfigPaths(gameId, draft.configPaths),
      discord: () => api.setGameExtensionSettings(gameId, DISCORD_ID, draft.discord ?? {}),
    };
    const name = library.title(gameId);
    const results: PartResult[] = [];
    for (const part of dirtyParts(draft, original)) {
      try {
        await calls[part]();
        results.push({ part, ok: true });
        activity.add('info', 'library', `${name}: ${PART_LABELS[part].toLowerCase()} saved`);
      } catch (caught) {
        const error = withFields(toEngineError(caught));
        results.push({ part, ok: false, error });
        activity.add('error', 'library', `${name}: ${PART_LABELS[part].toLowerCase()} not saved: ${error.message}`);
      }
    }
    await library.refresh(gameId);
    return results;
  }
}

export const gameEdit = new GameEditStore();
