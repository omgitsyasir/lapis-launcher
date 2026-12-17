import { tick } from 'svelte';
import { api, toEngineError } from '../api';
import { cleanText } from '../friend-rows';
import { friendForOffer } from '../friend-send';
import { describeP2pError } from '../p2p-errors';
import type { IncomingOffer, OutgoingOffer, P2pEvent } from '../p2p-types';
import type { EngineError } from '../types';
import { activity } from './activity.svelte';
import { extensions } from './extensions.svelte';
import { friends } from './friends.svelte';
import { toasts } from './toasts.svelte';
import { transfers } from './transfers.svelte';
import { ui } from './ui.svelte';

/** Nothing here runs on its own: every accept, install and send waits for a click. */
class P2pOffersStore {
  incoming = $state<IncomingOffer[]>([]);
  outgoing = $state<OutgoingOffer[]>([]);
  /** Extension pulls in flight, by offer. */
  progress = $state<Record<string, { done: number; total: number }>>({});
  /** The last action's error, by offer id or share. */
  errors = $state<Record<string, EngineError>>({});
  pending = $state<Record<string, true>>({});
  #known = new Set<string>();
  #seen = false;

  isPending = (key: string): boolean => this.pending[key] === true;

  clear(): void {
    this.incoming = [];
    this.outgoing = [];
    this.progress = {};
    this.#known.clear();
    this.#seen = false;
  }

  async readAll(): Promise<void> {
    await Promise.all([this.readIncoming(), this.readOutgoing()]);
  }

  async readIncoming(): Promise<void> {
    try {
      this.incoming = await api.p2pIncoming();
    } catch (caught) {
      activity.add('error', 'p2p', describeP2pError(toEngineError(caught)));
      return;
    }
    for (const offer of this.incoming) {
      if (this.#seen && !this.#known.has(offer.offerId)) {
        const what = offer.kind === 'game' ? 'a game' : 'an extension';
        activity.add('info', 'p2p', `${cleanText(offer.from.name)} offers ${what}`);
        this.#tellAboutFriend(offer, what);
      }
      this.#known.add(offer.offerId);
    }
    this.#seen = true;
  }

  /** A new offer from a friend's device raises a toast; it only points at the offer, nothing is accepted. */
  #tellAboutFriend(offer: IncomingOffer, what: string): void {
    const friend = friendForOffer(offer.from.deviceId, friends.list);
    if (friend?.state !== 'friend') return;
    const name = friends.rows.find((row) => row.userId === friend.userId)?.label ?? 'A friend';
    toasts.push(`${name} wants to send you ${what}`, 'info', {
      label: 'Review',
      run: async () => {
        ui.friendsTab = 'friends';
        ui.go({ kind: 'friends' });
        // The offers sit at the end of a long page: bring them into view and move focus there.
        await tick();
        const heading = document.getElementById('offers-for-you');
        heading?.scrollIntoView({ block: 'start' });
        heading?.focus({ preventScroll: true });
      },
    });
  }

  async readOutgoing(): Promise<void> {
    try {
      this.outgoing = await api.p2pOutgoing();
    } catch (caught) {
      activity.add('error', 'p2p', describeP2pError(toEngineError(caught)));
    }
  }

  apply(event: P2pEvent): void {
    if (event.type === 'incomingChanged') void this.readIncoming();
    else if (event.type === 'outgoingChanged') void this.readOutgoing();
    else if (event.type === 'extensionProgress') {
      this.progress[event.offerId] = { done: event.bytesDone, total: event.bytesTotal };
    }
  }

  async #act(key: string, work: () => Promise<unknown>): Promise<EngineError | null> {
    if (this.pending[key]) return null;
    this.pending[key] = true;
    delete this.errors[key];
    try {
      await work();
      return null;
    } catch (caught) {
      const error = toEngineError(caught);
      this.errors[key] = error;
      activity.add('error', 'p2p', describeP2pError(error));
      return error;
    } finally {
      delete this.pending[key];
    }
  }

  accept = (offerId: string) => this.#act(offerId, () => api.p2pAccept(offerId));
  decline = (offerId: string) => this.#act(offerId, () => api.p2pDecline(offerId));

  installGame = (offerId: string, destination: string) =>
    this.#act(offerId, async () => {
      await api.p2pInstallGame(offerId, destination);
      // The job is in the engine's list; its events may not have arrived yet.
      await transfers.readAll().catch(() => undefined);
      activity.add('info', 'p2p', 'The game is installing; follow it in Transfers.');
    });

  /** Arrives disabled; the person turns it on in Extensions. */
  installExtension = (offerId: string) =>
    this.#act(offerId, async () => {
      const installed = await api.p2pInstallExtension(offerId);
      delete this.progress[offerId];
      activity.add('info', 'p2p', `Installed ${installed.displayName} ${installed.version}; it is disabled.`);
      await extensions.reread();
    });

  /** Returns the error, if any, so the send dialog can show it with its code. */
  offerGame = (gameId: string, friendIds: string[]) =>
    this.#act(`send:${gameId}`, async () => {
      await api.p2pOfferGame(gameId, friendIds);
      await this.readOutgoing();
    });

  offerExtension = (extensionId: string, friendIds: string[]) =>
    this.#act(`send:${extensionId}`, async () => {
      await api.p2pOfferExtension(extensionId, friendIds);
      await this.readOutgoing();
    });

  withdraw = (share: string, friendId?: string) =>
    this.#act(`withdraw:${share}:${friendId ?? ''}`, async () => {
      await api.p2pWithdraw(share, friendId);
      await this.readOutgoing();
    });
}

export const p2pOffers = new P2pOffersStore();
