// The lapis-p2p extension as the launcher sees it. Shapes match the Rust commands, field for field.

import type { InstalledExtension } from './types';

export type P2pState = 'unavailable' | 'starting' | 'running' | 'incompatible' | 'failed';

export interface P2pStatus {
  state: P2pState;
  detail: string | null;
  deviceId: string | null;
  deviceName: string | null;
  version: string | null;
  installed: boolean;
  enabled: boolean;
}

export type FriendRole = 'restricted' | 'full' | 'admin';

export interface Friend {
  deviceId: string;
  name: string;
  role: FriendRole;
  /** disconnected | dialing | connected-lan | connected-wan | relayed */
  state: string;
  transport: string | null;
  rttMillis: number | null;
}

export type PairMode = 'code' | 'invite';

export interface PairingInfo {
  sessionId: string;
  mode: PairMode;
  code: string | null;
  uri: string | null;
  /** RFC 3339. */
  expiresAt: string;
}

/**
 * One of the user's own devices: a peer with role `full` or `admin`, or one that paired as a
 * device but was not promoted yet (`linking`, role still `restricted`).
 */
export interface P2pDevice extends Friend {
  linking: boolean;
}

/** `missing`: the `lapis-p2p-sync` extension is not installed, so linking works but nothing syncs yet. */
export type SyncExtensionState = 'missing' | 'ready';

export interface DeviceLinkResult {
  device: Friend;
  /** `false`: paired but not promoted; the device is listed as `linking` until it is finished. */
  promoted: boolean;
  syncExtension: SyncExtensionState;
}

/** What the sync extension reports for one device (`x.members`); everything but the id may be absent. */
export interface DeviceMember {
  deviceId: string;
  name?: string | null;
  role?: FriendRole | null;
  online?: boolean | null;
  /** The engine's id for the device, to join with `devices()` and call `forgetDevice`. */
  engineDeviceId?: string | null;
  lastPullAt?: string | null;
  headSeq?: number | null;
  /** ok | behind | offline | stuck */
  state?: string | null;
}

export type OfferKind = 'game' | 'extension';

export interface OutgoingFriend {
  deviceId: string;
  name: string | null;
  offeredAt: string;
  expiresAt: string;
  bytesDone: number | null;
  bytesTotal: number | null;
}

export interface OutgoingOffer {
  share: string;
  kind: OfferKind;
  title: string;
  gameId: string | null;
  extensionId: string | null;
  version: string | null;
  withdrawn: boolean;
  withdrawnReason: string | null;
  friends: OutgoingFriend[];
}

export type IncomingState =
  | 'pending' | 'receiving' | 'ready' | 'installing' | 'done' | 'invalid' | 'failed';

export interface OfferSummary {
  title?: string;
  canonicalId?: string;
  sizeBytes?: number;
  fileCount?: number;
  id?: string;
  version?: string;
  displayName?: string;
}

export interface IncomingOffer {
  offerId: string;
  from: { deviceId: string; name: string };
  kind: OfferKind;
  state: IncomingState;
  receivedAt: string;
  summary: OfferSummary | null;
  error: { code: string; message: string } | null;
}

export type P2pEvent =
  | { type: 'statusChanged'; status: P2pStatus }
  | { type: 'friendsChanged' }
  | { type: 'pairing'; ok: boolean; message: string }
  | { type: 'incomingChanged' }
  | { type: 'outgoingChanged' }
  | { type: 'connectionChanged' }
  | { type: 'extensionProgress'; offerId: string; bytesDone: number; bytesTotal: number };

export interface P2pApi {
  p2pStatus(): Promise<P2pStatus>;
  p2pRetry(): Promise<P2pStatus>;
  p2pSetEnabled(enabled: boolean): Promise<void>;
  p2pSetDeviceName(name: string): Promise<void>;
  p2pForgetDevice(): Promise<void>;
  p2pPairStart(mode: PairMode): Promise<PairingInfo>;
  p2pPairAccept(codeOrUri: string, name?: string): Promise<Friend>;
  p2pPairCancel(sessionId: string): Promise<void>;
  /** Restricted peers only; the user's own devices are `p2pDevices`. */
  p2pFriends(): Promise<Friend[]>;
  p2pRenameFriend(deviceId: string, name: string): Promise<void>;
  p2pRemoveFriend(deviceId: string): Promise<void>;
  /** The code (`D-...`) or link carries a device marker; only the device flow takes it. */
  p2pDevicePairStart(mode: PairMode): Promise<PairingInfo>;
  /** Refuses a friend code (`p2p.notADeviceCode`). Grants the other device role `full`. */
  p2pDevicePairAccept(codeOrUri: string, name?: string): Promise<DeviceLinkResult>;
  p2pDevicePairCancel(sessionId: string): Promise<void>;
  /** Retries the promotion; only for a device listed as `linking` (`p2p.notADevicePair` otherwise). */
  p2pDeviceFinishLinking(deviceId: string): Promise<DeviceLinkResult>;
  p2pDevices(): Promise<P2pDevice[]>;
  /** Stops syncing but stays friends: the peer goes back to `restricted`. */
  p2pDeviceUnlink(deviceId: string): Promise<void>;
  /** Unpairs the peer, then (with the engine id from `p2pDeviceMembers`) forgets the device in the engine. */
  p2pDeviceRemove(deviceId: string, engineDeviceId?: string): Promise<void>;
  /** The sync extension's member list, or `[]` when the extension or its remote is absent. */
  p2pDeviceMembers(): Promise<DeviceMember[]>;
  /** Points the sync extension at the daemon again and adds its remote if missing ("Repair"). */
  p2pDeviceSyncRepair(): Promise<SyncExtensionState>;
  p2pOfferGame(gameId: string, friendIds: string[]): Promise<void>;
  p2pOfferExtension(extensionId: string, friendIds: string[]): Promise<void>;
  p2pWithdraw(share: string, friendId?: string): Promise<void>;
  p2pOutgoing(): Promise<OutgoingOffer[]>;
  p2pIncoming(): Promise<IncomingOffer[]>;
  p2pAccept(offerId: string): Promise<void>;
  p2pDecline(offerId: string): Promise<void>;
  /** The job then shows up in the Transfers list. */
  p2pInstallGame(offerId: string, destination: string): Promise<void>;
  /** Arrives disabled; the person turns it on in Extensions. */
  p2pInstallExtension(offerId: string): Promise<InstalledExtension>;
  /** The library folder a received game goes into, or `null` if cancelled. */
  pickLibraryFolder(): Promise<string | null>;
  subscribeP2p(handler: (event: P2pEvent) => void): Promise<() => void>;
}
