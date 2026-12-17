import { cleanText, type FriendRow } from '../friend-rows';
import { friendForOffer, sendPlan, type SendDevice, type SendPlan } from '../friend-send';
import type { FriendDto } from '../friends-types';
import type { EngineError } from '../types';
import { friends } from './friends.svelte';
import { library } from './library.svelte';
import { p2p } from './p2p.svelte';
import { p2pOffers } from './p2p-offers.svelte';
import { toasts } from './toasts.svelte';
import { ui } from './ui.svelte';

/** What opened the dialog: a friend (pick a game), or a game (pick friends). */
export interface SendRequest {
  friendId?: string;
  gameId?: string;
}

export interface SendTarget {
  friend: FriendDto;
  row: FriendRow;
  plan: SendPlan;
}

/** A game can be sent to a friend's device; the receiver always has to accept. Nothing here accepts. */
class FriendSendStore {
  request = $state<SendRequest | null>(null);
  /** The device chosen per friend (`SendDevice.deviceId`), only ever under the 'pick' verdict. */
  chosen = $state<Record<string, string>>({});
  /** Friends ticked in the picker that starts from a game. */
  ticked = $state<string[]>([]);
  game = $state<string | null>(null);
  error = $state<EngineError | null>(null);

  /** Every friend (state 'friend') with what can be done about sending to them; live with the events. */
  targets = $derived.by((): SendTarget[] => {
    const out: SendTarget[] = [];
    for (const row of friends.groups.friends) {
      const friend = friends.list.find((item) => item.userId === row.userId);
      if (friend) out.push({ friend, row, plan: sendPlan(friend, p2p.friends, p2p.running) });
    }
    return out;
  });

  gameId = $derived(this.request?.gameId ?? this.game);

  /** The people the send goes to: the one friend, or the ticked ones that can still be reached. */
  chosenTargets = $derived.by((): SendTarget[] => {
    const request = this.request;
    if (!request) return [];
    const wanted = request.friendId ? [request.friendId] : this.ticked;
    return this.targets.filter((target) => wanted.includes(target.row.userId));
  });

  open(request: SendRequest): void {
    this.request = request;
    this.chosen = {};
    this.ticked = [];
    this.game = null;
    this.error = null;
    void friends.refreshList();
    if (p2p.running) void p2p.refreshFriends();
  }

  close(): void {
    this.request = null;
  }

  planOf = (userId: string): SendTarget | null => this.targets.find((item) => item.row.userId === userId) ?? null;

  /** The device a send to this person uses, or null while none is settled (pick) or none can be reached. */
  deviceFor(target: SendTarget): SendDevice | null {
    if (target.plan.verdict === 'ready') return target.plan.reachable[0] ?? null;
    if (target.plan.verdict !== 'pick') return null;
    return target.plan.reachable.find((device) => device.deviceId === this.chosen[target.row.userId]) ?? null;
  }

  canSend = $derived(
    this.gameId !== null &&
      this.chosenTargets.length > 0 &&
      this.chosenTargets.every((target) => this.deviceFor(target)?.p2pId),
  );

  busy = $derived(this.gameId !== null && p2pOffers.isPending(`send:${this.gameId}`));

  /** Who is on the other end of a daemon device id: a friend's row, never a pending or blocked person. */
  senderOf(p2pDeviceId: string): FriendRow | null {
    const friend = friendForOffer(p2pDeviceId, friends.list);
    return friend?.state === 'friend' ? (friends.rows.find((row) => row.userId === friend.userId) ?? null) : null;
  }

  /** One call per friend, so one failure does not hide the others. Resolves the first error, if any. */
  async send(): Promise<EngineError | null> {
    const gameId = this.gameId;
    if (!gameId || !this.canSend || this.busy) return null;
    const title = cleanText(library.title(gameId));
    const sentTo: string[] = [];
    const done: string[] = [];
    let first: EngineError | null = null;
    for (const target of this.chosenTargets) {
      const p2pId = this.deviceFor(target)?.p2pId;
      if (!p2pId) continue;
      const error = await p2pOffers.offerGame(gameId, [p2pId]);
      if (error) first ??= error;
      else {
        sentTo.push(target.row.label);
        done.push(target.row.userId);
      }
    }
    this.error = first;
    this.ticked = this.ticked.filter((id) => !done.includes(id));
    if (sentTo.length > 0) {
      toasts.push(`Offered ${title} to ${sentTo.join(', ')}. They have to accept it.`, 'info', {
        label: 'Review',
        run: () => {
          ui.friendsTab = 'friends';
          ui.go({ kind: 'friends' });
        },
      });
    }
    if (!first) this.close();
    return first;
  }
}

export const friendSend = new FriendSendStore();
