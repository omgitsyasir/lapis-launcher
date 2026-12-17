// The in-game friend toasts switch: core's friend settings (`friends.toastsInGame` is an engine
// setting on this device; the HUD has none). Pure over the two calls it needs.

import { NEEDS_CORE } from './pending-actions-logic.ts';
import type { FriendsApi } from './friends-types';
import type { EngineError } from './types';

/** The switch, or null while core has no friend settings: the window then hides it. */
export async function readToastsInGame(api: Pick<FriendsApi, 'friendSettings'>): Promise<boolean | null> {
  try {
    return (await api.friendSettings()).toastsInGame;
  } catch (caught) {
    if ((caught as { code?: unknown } | null)?.code === NEEDS_CORE) return null;
    throw caught;
  }
}

export const writeToastsInGame = (api: Pick<FriendsApi, 'setFriendSettings'>, on: boolean): Promise<void> =>
  api.setFriendSettings({ toastsInGame: on });

export interface ToastsTarget {
  toastsInGame: boolean | null;
  toastsError: EngineError | null;
}

/** Keeps `target` in step with core. A read that overlaps a write or a later read is dropped, so it
 * cannot undo the user's flip; a failed read keeps the value and leaves its error to be shown. */
export function createToastsSwitch(
  api: Pick<FriendsApi, 'friendSettings' | 'setFriendSettings'>,
  target: ToastsTarget,
  toError: (caught: unknown) => EngineError,
) {
  let latest = 0;
  let writing = 0;
  return {
    async read(): Promise<void> {
      const mine = ++latest;
      const stale = () => mine !== latest || writing > 0;
      try {
        const value = await readToastsInGame(api);
        if (stale()) return;
        target.toastsInGame = value;
        target.toastsError = null;
      } catch (caught) {
        if (!stale()) target.toastsError = toError(caught);
      }
    },
    async write(on: boolean): Promise<void> {
      latest++;
      writing++;
      try {
        await writeToastsInGame(api, on);
        target.toastsInGame = on;
        target.toastsError = null;
      } finally {
        latest++;
        writing--;
      }
    },
  };
}
