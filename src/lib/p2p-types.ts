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
  publisherKey?: string;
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
  p2pFriends(): Promise<Friend[]>;
  p2pRenameFriend(deviceId: string, name: string): Promise<void>;
  p2pRemoveFriend(deviceId: string): Promise<void>;
  p2pOfferGame(gameId: string, friendIds: string[]): Promise<void>;
  p2pOfferExtension(extensionId: string, friendIds: string[]): Promise<void>;
  p2pWithdraw(share: string, friendId?: string): Promise<void>;
  p2pOutgoing(): Promise<OutgoingOffer[]>;
  p2pIncoming(): Promise<IncomingOffer[]>;
  p2pAccept(offerId: string): Promise<void>;
  p2pDecline(offerId: string): Promise<void>;
  /** The job then shows up in the Transfers list. */
  p2pInstallGame(offerId: string, destination: string): Promise<void>;
  /** Arrives disabled and unapproved. */
  p2pInstallExtension(offerId: string): Promise<InstalledExtension>;
  /** The library folder a received game goes into, or `null` if cancelled. */
  pickLibraryFolder(): Promise<string | null>;
  subscribeP2p(handler: (event: P2pEvent) => void): Promise<() => void>;
}
