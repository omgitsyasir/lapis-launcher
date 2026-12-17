import { api, toEngineError } from '../api';
import type { EngineError } from '../types';
import { friends } from './friends.svelte';

/** What a friend row or request can be told to do. No UI text here: components use `friendErrorText`. */
class FriendActions {
  /** Busy flags by `action:userId`. */
  pending = $state<Record<string, boolean>>({});
  /** The last error of each, by the same key. */
  errors = $state<Record<string, EngineError | null>>({});

  /** The new id last sent for each rotating friend. */
  rotationSent = $state<Record<string, string>>({});

  accept = (userId: string) => this.#run('accept', userId, () => api.acceptFriend(userId));
  remove = (userId: string) => this.#run('remove', userId, () => api.removeFriend(userId));
  block = (userId: string) => this.#run('block', userId, () => api.blockFriend(userId));
  unblock = (userId: string) => this.#run('unblock', userId, () => api.unblockFriend(userId));
  rename = (userId: string, nickname: string | null) =>
    this.#run('rename', userId, () => api.setFriendNickname(userId, nickname));
  acceptRotation = (oldUserId: string, newUserId: string) => {
    this.rotationSent[oldUserId] = newUserId;
    return this.#run('rotation', oldUserId, () => api.acceptRotation(oldUserId, newUserId));
  };

  async #run(action: string, userId: string, call: () => Promise<void>): Promise<EngineError | null> {
    const key = `${action}:${userId}`;
    this.pending[key] = true;
    this.errors[key] = null;
    try {
      await call();
      await friends.refreshList();
      if (action === 'rotation') await friends.refreshCollisions();
      return null;
    } catch (caught) {
      const error = toEngineError(caught);
      // Another key was announced since the list was read: show that one before saying so.
      if (error.code === 'friends.rotationMismatch') await friends.refreshList();
      this.errors[key] = error;
      return error;
    } finally {
      this.pending[key] = false;
    }
  }
}

export const friendActions = new FriendActions();
