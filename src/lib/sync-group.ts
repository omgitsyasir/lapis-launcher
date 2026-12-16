// The device-group remote (`lapis-p2p-sync`) as the page shows it: a header chip with its one action
// and one line per device from the member list. It has no usage bar and is not a cloud or folder. Pure.

import { relativeTime } from './cloud-status.ts';
import type { DeviceMember } from './p2p-types';
import type { ChipTone } from './sync-logic.ts';
import type { RemoteDto } from './sync-types';

export const GROUP_EXTENSION = 'lapis-p2p-sync';
export const NOT_CONFIGURED = 'remote.daemon-not-configured';

export const isGroupRemote = (remote: Pick<RemoteDto, 'extensionId'>): boolean =>
  remote.extensionId === GROUP_EXTENSION;

/** What the header button does: re-apply the daemon address, or go to Settings > P2P. */
export type GroupAction = { kind: 'repair' | 'p2pSettings'; label: string };

export interface GroupHeader {
  label: string;
  tone: ChipTone;
  action: GroupAction | null;
}

/** The chip for the group remote's status; `null` while there is no such remote. */
export function groupHeader(remote: Pick<RemoteDto, 'status'> | null): GroupHeader | null {
  if (!remote) return null;
  const { state, code } = remote.status;
  switch (state) {
    case 'ok':
      return { label: 'Syncing with your devices', tone: 'installed', action: null };
    case 'degraded':
      return { label: 'Some devices are offline', tone: 'warn', action: null };
    case 'offline':
      return {
        label: 'Peer-to-peer is not running',
        tone: 'neutral',
        action: { kind: 'p2pSettings', label: 'Open P2P settings' },
      };
    case 'error':
      return code === NOT_CONFIGURED
        ? { label: 'Not set up', tone: 'error', action: { kind: 'repair', label: 'Repair' } }
        : { label: 'Something went wrong', tone: 'error', action: null };
    default:
      return { label: 'Needs attention', tone: 'warn', action: null };
  }
}

const MEMBER_LABELS: Record<string, string> = {
  ok: 'Up to date',
  behind: 'Catching up',
  offline: 'Offline',
};

/** "Up to date", "Catching up", "Offline" or "Stuck: last pulled 2 h ago", with the last pull. */
export function memberText(member: Pick<DeviceMember, 'state' | 'lastPullAt'> | null, now: number): string | null {
  if (!member) return null;
  const pulled = member.lastPullAt ? relativeTime(member.lastPullAt, now) : null;
  if (member.state === 'stuck') return pulled ? `Stuck: last pulled ${pulled}` : 'Stuck';
  const label = member.state ? MEMBER_LABELS[member.state] : undefined;
  if (!label) return pulled ? `Last pulled ${pulled}` : null;
  return pulled ? `${label} · last pulled ${pulled}` : label;
}
