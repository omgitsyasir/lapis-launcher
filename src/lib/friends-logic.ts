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

/** The engine's refusal of a device code entered where a friend code belongs. */
export const isDeviceCodeError = (error: { code: string } | null): boolean =>
  error?.code === 'p2p.deviceCode';
