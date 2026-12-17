// Devices & sync as the page shows it: the overall state, one remote's chip and main action, what
// a remote syncs, and the join of the engine's devices with the paired ones. Pure.

import { relativeTime } from './cloud-status.ts';
import type { DeviceMember, P2pDevice } from './p2p-types';
import type { Dataset, DeviceDto, RemoteDto, RemoteState, RemoteStatus, SyncStatus } from './sync-types';

export type ChipTone = 'installed' | 'neutral' | 'syncing' | 'warn' | 'error';

export const DATASETS: { id: Dataset; label: string }[] = [
  { id: 'library', label: 'Library' },
  { id: 'playtime', label: 'Playtime' },
  { id: 'achievements', label: 'Achievements' },
  { id: 'history', label: 'Play history' },
  { id: 'configProfiles', label: 'Game settings profiles' },
  { id: 'saves', label: 'Saves' },
];

/** Datasets in the engine's order, whatever order they came in. */
export const sortDatasets = (datasets: Dataset[]): Dataset[] =>
  DATASETS.map((item) => item.id).filter((id) => datasets.includes(id));

/** "Everything", or the names when there are few. */
export function datasetSummary(datasets: Dataset[]): string {
  const chosen = sortDatasets(datasets);
  if (chosen.length === DATASETS.length) return 'Everything';
  const names = chosen.map((id) => DATASETS.find((item) => item.id === id)?.label ?? id);
  if (names.length <= 3) return names.join(', ');
  return `${names.slice(0, 2).join(', ')} and ${names.length - 2} more`;
}

// Providers

export type Provider = 'gdrive' | 'onedrive' | 'dropbox' | 's3' | 'webdav' | 'fs' | 'other';

export const PROVIDER_NAMES: Record<Provider, string> = {
  gdrive: 'Google Drive',
  onedrive: 'OneDrive',
  dropbox: 'Dropbox',
  s3: 'S3-compatible storage',
  webdav: 'WebDAV',
  fs: 'Local or network folder',
  other: 'Cloud storage',
};

/** Providers that sign in through the browser. */
export const OAUTH_PROVIDERS: readonly Provider[] = ['gdrive', 'onedrive', 'dropbox'];

/** Providers that are set up with keys, a login or a path, never a sign-in. */
export const KEY_PROVIDERS: readonly Provider[] = ['s3', 'webdav', 'fs'];

/** The storage a remote uses, from its config (`backend`, or `provider` in older mock data). */
export function remoteProvider(config: Record<string, unknown>): Provider {
  const raw = config.backend ?? config.provider;
  const known = Object.keys(PROVIDER_NAMES).find((key) => key === raw);
  return known && known !== 'other' ? (known as Provider) : 'other';
}

/** The remote's config says its files are encrypted (the default); `none` stores plaintext. */
export const isEncrypted = (config: Record<string, unknown>): boolean => config.encryption !== 'none';

// Remote chip and main action

const CHIPS: Record<RemoteState, { label: string; tone: ChipTone }> = {
  ok: { label: 'Connected', tone: 'installed' },
  degraded: { label: 'Partly working', tone: 'warn' },
  offline: { label: 'Offline', tone: 'neutral' },
  authRequired: { label: 'Sign-in needed', tone: 'warn' },
  locked: { label: 'Locked', tone: 'warn' },
  error: { label: 'Error', tone: 'error' },
};

export function remoteChip(state: RemoteState, syncing = false): { label: string; tone: ChipTone } {
  return syncing ? { label: 'Syncing', tone: 'syncing' } : CHIPS[state];
}

export type RemoteActionKind = 'authorize' | 'unlock' | 'create' | 'editConfig';

/** The one button a remote's status asks for, or `null` when it needs nothing. */
export function remoteAction(
  remote: Pick<RemoteDto, 'status' | 'config'>,
): { kind: RemoteActionKind; label: string } | null {
  const action = remote.status.action;
  const keyed = KEY_PROVIDERS.includes(remoteProvider(remote.config));
  switch (action) {
    // A key-based remote that needs keys is never "signed in": it is edited.
    case 'authorize':
      return keyed ? { kind: 'editConfig', label: 'Edit settings' } : { kind: 'authorize', label: 'Sign in' };
    case 'editConfig':
      return { kind: 'editConfig', label: 'Edit settings' };
    // No encryption, no passphrase step.
    case 'unlock':
      return isEncrypted(remote.config) ? { kind: 'unlock', label: 'Unlock' } : null;
    case 'create':
      return isEncrypted(remote.config) ? { kind: 'create', label: 'Set a passphrase' } : null;
    default:
      return null;
  }
}

/** Whether Lock is offered: encrypted, connected and not locked. */
export const canLock = (remote: Pick<RemoteDto, 'status' | 'config'>): boolean =>
  isEncrypted(remote.config) && remote.status.state === 'ok';

/** 0..1 when both numbers are present (nothing reports them yet); otherwise `null`. */
export function usageShare(status: Pick<RemoteStatus, 'usedBytes' | 'quotaBytes'>): number | null {
  const { usedBytes, quotaBytes } = status;
  if (typeof usedBytes !== 'number' || typeof quotaBytes !== 'number' || quotaBytes <= 0) return null;
  return Math.min(1, Math.max(0, usedBytes / quotaBytes));
}

// This device

export type Overall =
  | { kind: 'off' }
  | { kind: 'syncing' }
  | { kind: 'attention' }
  | { kind: 'synced'; at: string | null };

/** How syncing stands for this device: from the remotes, the status and a pass in flight. */
export function overallState(
  remotes: Pick<RemoteDto, 'status' | 'lastSyncAt'>[],
  status: Pick<SyncStatus, 'state' | 'lastSyncAt'> | null,
  syncing: boolean,
): Overall {
  if (remotes.length === 0) return { kind: 'off' };
  if (syncing || status?.state === 'syncing') return { kind: 'syncing' };
  if (status?.state === 'error' || remotes.some((item) => item.status.state !== 'ok')) {
    return { kind: 'attention' };
  }
  const times = remotes.map((item) => item.lastSyncAt).filter((at): at is string => at !== null);
  const latest = times.sort().at(-1) ?? status?.lastSyncAt ?? null;
  return { kind: 'synced', at: latest };
}

export function overallChip(overall: Overall, now: number): { label: string; tone: ChipTone } {
  switch (overall.kind) {
    case 'off':
      return { label: 'Off', tone: 'neutral' };
    case 'syncing':
      return { label: 'Syncing', tone: 'syncing' };
    case 'attention':
      return { label: 'Needs attention', tone: 'warn' };
    default:
      return {
        label: overall.at ? `Synced ${relativeTime(overall.at, now)}` : 'Synced',
        tone: 'installed',
      };
  }
}

/** A device name is 1 to 64 characters once trimmed. */
export const validDeviceName = (name: string): boolean => {
  const length = [...name.trim()].length;
  return length >= 1 && length <= 64;
};

const OS_NAMES: Record<string, string> = { windows: 'Windows', linux: 'Linux', macos: 'macOS' };

export const osLabel = (os: string | null): string => (os ? (OS_NAMES[os] ?? os) : 'Unknown system');

// Addresses

/** What the engine side accepts to open: `https://`, at most 4096 bytes, no whitespace, quotes or
 *  control characters. Mirrors `open_url.rs`. */
export function isOpenableUrl(url: string): boolean {
  if (new TextEncoder().encode(url).length > 4096) return false;
  if (!/^https:\/\/./i.test(url)) return false;
  return !/[\s"'`\p{Cc}]/u.test(url);
}

// Other devices

/** One of the user's other devices, from the engine, the pairing service or both. */
export interface DeviceRowData {
  key: string;
  name: string;
  os: string | null;
  /** The engine's id, to forget it. */
  engineDeviceId: string | null;
  /** The pairing id, to unlink or remove it. */
  p2pDeviceId: string | null;
  /** Paired as one of yours but not finished. */
  linking: boolean;
  online: boolean;
  /** What the sync extension reports for it, when it does. */
  member: DeviceMember | null;
  lastSyncAt: string | null;
  /** Ids of the remotes its changes came through. */
  via: string[];
}

const isOnline = (state: string): boolean => state.startsWith('connected') || state === 'relayed';

/** Joins `devices()` with `p2pDevices()` through the sync extension's members (`engineDeviceId`).
 *  Devices only one side knows about still get a row; this device never does. */
export function joinDevices(
  devices: DeviceDto[],
  paired: P2pDevice[],
  members: DeviceMember[],
): DeviceRowData[] {
  const rows: DeviceRowData[] = [];
  const used = new Set<string>();
  for (const device of devices.filter((item) => !item.isThisDevice)) {
    const member = members.find((item) => item.engineDeviceId === device.deviceId);
    const link = member ? paired.find((item) => item.deviceId === member.deviceId) : undefined;
    if (link) used.add(link.deviceId);
    rows.push({
      key: `engine:${device.deviceId}`,
      name: device.name,
      os: device.os,
      engineDeviceId: device.deviceId,
      p2pDeviceId: link?.deviceId ?? null,
      linking: link?.linking ?? false,
      online: member?.online ?? (link ? isOnline(link.state) : false),
      member: member ?? null,
      lastSyncAt: device.lastSyncAt,
      via: device.via,
    });
  }
  for (const link of paired.filter((item) => !used.has(item.deviceId))) {
    const member = members.find((item) => item.deviceId === link.deviceId);
    rows.push({
      key: `p2p:${link.deviceId}`,
      name: link.name,
      os: null,
      engineDeviceId: member?.engineDeviceId ?? null,
      p2pDeviceId: link.deviceId,
      linking: link.linking,
      online: member?.online ?? isOnline(link.state),
      member: member ?? null,
      lastSyncAt: null,
      via: [],
    });
  }
  return rows;
}

/** "Last synced 2 h ago", or "Never synced". */
export const lastSyncedText = (at: string | null, now: number): string =>
  at ? `Last synced ${relativeTime(at, now)}` : 'Never synced';

/** The names of the remotes a device syncs through ("via Google Drive"), or `null` for none. */
export function viaText(via: string[], remotes: Pick<RemoteDto, 'remoteId' | 'name'>[]): string | null {
  const names = via
    .map((id) => remotes.find((item) => item.remoteId === id)?.name)
    .filter((name): name is string => name !== undefined);
  return names.length > 0 ? `via ${names.join(', ')}` : null;
}

/** "4:05" left until `expiresAt`, and whether it has passed. */
export function countdown(expiresAt: string, now: number): { text: string; expired: boolean } {
  const left = Math.max(0, Date.parse(expiresAt) - now);
  const seconds = Math.floor(left / 1000);
  return {
    text: `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`,
    expired: left === 0,
  };
}

/** A join request needs a way to reach the other device: a remote, or a paired device. */
export const canSendJoinRequest = (
  remotes: readonly unknown[],
  devices: readonly Pick<DeviceDto, 'isThisDevice'>[],
): boolean => remotes.length > 0 || devices.some((device) => !device.isThisDevice);
