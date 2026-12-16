import { api, toEngineError } from '../api';
import { needsCore } from '../pending-actions-logic';
import type { EngineError } from '../types';
import { activity } from './activity.svelte';
import { library } from './library.svelte';

/** "These are different games": undoes the merge of two records of one game. When the core in
 *  use does not have the call (`lapis.needsCore`), the menu entry goes away, with no message. */
class SplitAliasStore {
  unavailable = $state(false);
  busy = $state(false);
  error = $state<EngineError | null>(null);

  /** True when the record was split apart. */
  async split(gameId: string, aliasId: string): Promise<boolean> {
    if (this.busy) return false;
    this.busy = true;
    this.error = null;
    try {
      await api.splitAlias(aliasId);
      activity.add('info', 'library', `${library.title(gameId)}: split a merged record apart`);
      // Each device shows the record installed on it; the library says which.
      await Promise.all([library.readAll(), library.refresh(gameId)]).catch(() => undefined);
      return true;
    } catch (caught) {
      const error = toEngineError(caught);
      if (needsCore(error)) this.unavailable = true;
      else this.error = error;
      return false;
    } finally {
      this.busy = false;
    }
  }
}

export const splitAlias = new SplitAliasStore();
