import type { EngineError } from './types';

const FRIENDLY: Record<string, string> = {
  'p2p.daemon-unavailable': 'The peer-to-peer service is not running. Check Settings › P2P.',
  'p2p.not-installed': 'The peer-to-peer extension is not installed.',
  'p2p.wrong-code': 'That code or link did not work. Check it and try again.',
  'p2p.not-friend': 'That device is not one of your friends.',
  'p2p.notADeviceCode': 'This is a friend code. To add a friend, use the Friends view.',
  'p2p.deviceCode': 'This code links your own device, not a friend. Add it in Devices & sync.',
  'p2p.notADevicePair': 'That device was not paired as one of yours.',
  'sync.remoteNotFound': 'That sync remote does not exist.',
  'p2p.not-shareable': 'This cannot be shared.',
  'p2p.game-running': 'Close the game first.',
  'p2p.overlay-present': 'An emulator is applied to this game. Remove it before sharing.',
  'p2p.files-changed': 'The game files changed since they were checked, so they cannot be shared as they are.',
  'p2p.bad-offer': 'This offer is invalid.',
  'p2p.rpc-error': 'The peer-to-peer service reported an error.',
  'p2p.timeout': 'The peer-to-peer service did not answer in time.',
  'p2p.running': 'This cannot be changed while the peer-to-peer service is running.',
  'extension.sourceConflict': 'An extension with this id was installed from somewhere else.',
  'extension.notUsable': 'This extension cannot be used: it has a problem.',
  'extension.integrity': 'A file in the package does not match what it lists. It may be damaged or altered.',
  'extension.wrongPlatform': 'This package is for a different operating system.',
  'extension.tooLarge': 'The package is larger than Lapis allows.',
};

/** Friendly text where there is some, else the message. The code stays visible. */
export function describeP2pError(error: { code: string; message: string }): string {
  // The daemon's message already names the entry and the problem, so it is used as given.
  if (error.code === 'p2p.connection-invalid') return `Not saved. ${error.message} (${error.code})`;
  return `${FRIENDLY[error.code] ?? error.message} (${error.code})`;
}

export const p2pErrorText = (error: EngineError | null): string =>
  error ? describeP2pError(error) : '';
