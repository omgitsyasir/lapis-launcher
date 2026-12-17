import type { FriendDto } from './friends-types';
import type { Friend, P2pDevice } from './p2p-types';

/** Which list of the Friends page is showing. */
export type FriendsTab = 'friends' | 'devices';

/**
 * Only friends: peers with role `restricted` that are not an unfinished device link. The engine
 * already keeps full and admin peers out of `friends()`; this guards the list all the same, so
 * your own devices never show up next to friends.
 */
export function onlyFriends(friends: Friend[], devices: Pick<P2pDevice, 'deviceId' | 'linking'>[]): Friend[] {
  const linking = new Set(devices.filter((item) => item.linking).map((item) => item.deviceId));
  return friends.filter((item) => item.role === 'restricted' && !linking.has(item.deviceId));
}

/**
 * The old peer list leaves out every peer that carries an identity friend: those are managed on the
 * Friends page, so they are not renamed or removed here. An empty friends list changes nothing.
 */
export function withoutIdentityPeers(peers: Friend[], friends: Pick<FriendDto, 'devices'>[]): Friend[] {
  const held = new Set(
    friends.flatMap((friend) =>
      friend.devices.flatMap((device) => device.transportIds.filter((id) => id.kind === 'p2p').map((id) => id.id)),
    ),
  );
  return peers.filter((peer) => !held.has(peer.deviceId));
}

/** The engine's refusal of a device code entered where a friend code belongs. */
export const isDeviceCodeError = (error: { code: string } | null): boolean =>
  error?.code === 'p2p.deviceCode';
