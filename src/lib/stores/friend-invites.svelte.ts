import { api, toEngineError } from '../api';
import { parseInvite } from '../friend-invite';
import type { Invite, InviteSummary } from '../friends-types';
import type { EngineError } from '../types';
import { friends } from './friends.svelte';
import { toasts } from './toasts.svelte';

/** Making invites (core's `text` is shown as it is), listing the open ones, and accepting one. */
class FriendInvitesStore {
  created = $state<Invite | null>(null);
  open = $state<InviteSummary[]>([]);
  busy = $state(false);
  error = $state<EngineError | null>(null);

  async refresh(): Promise<void> {
    try {
      this.open = await api.invites();
    } catch {
      this.open = [];
    }
  }

  async create(ttlSeconds: number): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    this.error = null;
    try {
      this.created = await api.createInvite(ttlSeconds);
      await this.refresh();
    } catch (caught) {
      this.error = toEngineError(caught);
    } finally {
      this.busy = false;
    }
  }

  async cancel(inviteId: string): Promise<void> {
    this.error = null;
    try {
      await api.cancelInvite(inviteId);
      if (this.created?.inviteId === inviteId) this.created = null;
    } catch (caught) {
      this.error = toEngineError(caught);
    }
    await this.refresh();
  }

  /** Null on success; otherwise what went wrong (a local `invite.notAnInvite`, which friendErrorText does not rewrite, before the engine is asked). */
  async accept(input: string): Promise<EngineError | null> {
    const parsed = parseInvite(input);
    if ('error' in parsed) return { code: 'invite.notAnInvite', message: parsed.error };
    this.busy = true;
    try {
      const userId = await api.acceptInvite(parsed.text);
      await friends.refreshList();
      await friends.readDocuments(userId);
      toasts.push('Request sent. They need to accept it too.', 'info');
      return null;
    } catch (caught) {
      return toEngineError(caught);
    } finally {
      this.busy = false;
    }
  }

  reset(): void {
    this.created = null;
    this.error = null;
  }
}

export const friendInvites = new FriendInvitesStore();
