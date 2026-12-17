// Sending a game to a friend: which of their devices can be reached right now. Pure; the
// store and the dialog read it. Only transport ids of kind 'p2p' count, and their id is the
// p2p daemon's `Friend.deviceId`, the id `p2pOfferGame` takes.

import { deviceLabel } from './device-label.ts';
import type { FriendDto } from './friends-types.ts';
import { connectionLabel, isOnline } from './p2p-status.ts';
import type { Friend } from './p2p-types.ts';
import type { PillTone } from './status.ts';

export type Reach = 'direct' | 'relayed' | 'connecting' | 'offline' | 'unknown';
/** 'elsewhere': no device of the friend is a p2p peer of this PC, so another of the user's PCs has to send. */
export type Verdict = 'p2p-off' | 'ready' | 'pick' | 'offline' | 'no-path' | 'elsewhere';
export type NoPathReason = 'not-connected';

export interface SendDevice {
  /** The launcher-side device id from `FriendDto.devices`. */
  deviceId: string;
  /** The daemon's id to send to: the best transport the daemon knows. */
  p2pId: string;
  label: string;
  reach: Reach;
  /** The daemon's connection text for the chip ("Connected (relay)"). */
  connection: string;
}

export interface SendPlan {
  verdict: Verdict;
  /** Set only for 'no-path'. */
  reason: NoPathReason | null;
  /** Direct devices that are peers here, in any connection state. */
  devices: SendDevice[];
  /** Those connected straight or through a relay, best first. */
  reachable: SendDevice[];
}

const REACH_ORDER: Reach[] = ['direct', 'relayed', 'connecting', 'offline', 'unknown'];

function reachOf(state: string): Reach {
  if (state === 'dialing') return 'connecting';
  if (state === 'disconnected') return 'offline';
  if (!isOnline(state)) return 'unknown';
  return state === 'relayed' ? 'relayed' : 'direct';
}

const rank = (reach: Reach): number => REACH_ORDER.indexOf(reach);

/** A friend's device as a p2p peer of this PC, by its best transport; null when it is not one. */
function peerDevice(device: FriendDto['devices'][number], held: Map<string, Friend>): SendDevice | null {
  const peers = device.transportIds.flatMap((transport) => {
    const peer = transport.kind === 'p2p' ? held.get(transport.id) : undefined;
    return peer ? [{ id: transport.id, peer, reach: reachOf(peer.state) }] : [];
  });
  const best = peers.sort((a, b) => rank(a.reach) - rank(b.reach))[0];
  if (!best) return null;
  return {
    deviceId: device.deviceId,
    p2pId: best.id,
    label: deviceLabel(best.peer.name, best.id),
    reach: best.reach,
    connection: connectionLabel(best.peer.state),
  };
}

/**
 * What can be done to send a game to `friend`, given the daemon's peers and whether it runs.
 * Only a device this PC has seen directly (`direct`) is offered; this never pairs one.
 */
export function sendPlan(friend: FriendDto, p2pFriends: Friend[], p2pRunning: boolean): SendPlan {
  const held = new Map(p2pFriends.map((item) => [item.deviceId, item]));
  const peers = friend.devices.flatMap((device) => {
    const found = peerDevice(device, held);
    return found ? [{ found, direct: device.direct }] : [];
  });
  const devices = peers.filter((peer) => peer.direct).map((peer) => peer.found);
  const reachable = devices.filter((device) => device.reach === 'direct' || device.reach === 'relayed')
    .sort((a, b) => rank(a.reach) - rank(b.reach));
  const plan = (verdict: Verdict, reason: NoPathReason | null = null): SendPlan =>
    ({ verdict, reason, devices, reachable });
  if (!p2pRunning) return plan('p2p-off');
  if (reachable.length === 1) return plan('ready');
  if (reachable.length > 1) return plan('pick');
  if (peers.length === 0) return plan('elsewhere');
  // Also true when the only peers here are not direct yet.
  if (devices.every((device) => device.reach === 'offline')) return plan('offline');
  return plan('no-path', 'not-connected');
}

/**
 * The friend one of whose devices holds this daemon id. A person who is a friend wins over a
 * pending or blocked entry; callers read `state` and ignore anything but 'friend'.
 */
export function friendForOffer(p2pDeviceId: string, friends: FriendDto[]): FriendDto | null {
  const holds = (friend: FriendDto): boolean =>
    friend.devices.some((device) => device.transportIds.some((id) => id.kind === 'p2p' && id.id === p2pDeviceId));
  const matches = friends.filter(holds);
  return matches.find((friend) => friend.state === 'friend') ?? matches[0] ?? null;
}

/** The chip a friend carries for a verdict. */
export const VERDICT_CHIP: Record<Verdict, { label: string; tone: PillTone }> = {
  ready: { label: 'Ready', tone: 'installed' },
  pick: { label: 'Choose a device', tone: 'accent' },
  // About her devices, not her presence: a friend can be online while none of her devices is connected.
  offline: { label: 'No device connected', tone: 'neutral' },
  'no-path': { label: 'No direct path', tone: 'warn' },
  'p2p-off': { label: 'Off', tone: 'neutral' },
  elsewhere: { label: 'Not from this PC', tone: 'neutral' },
};

/** The Settings page that can help: P2P when it is off, Connection when a known device could not be reached. */
export function settingsTarget(plan: Pick<SendPlan, 'verdict' | 'reason'>): 'p2p' | 'connection' | null {
  if (plan.verdict === 'p2p-off') return 'p2p';
  return plan.verdict === 'no-path' && plan.reason === 'not-connected' ? 'connection' : null;
}

/** Friends who can be sent to now first; the order is otherwise kept. */
export function sendableFirst<T extends { plan: Pick<SendPlan, 'verdict'> }>(targets: T[]): T[] {
  const ready = (target: T): boolean => target.plan.verdict === 'ready' || target.plan.verdict === 'pick';
  return [...targets.filter(ready), ...targets.filter((target) => !ready(target))];
}
