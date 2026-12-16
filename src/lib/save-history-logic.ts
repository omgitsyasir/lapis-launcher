// The save history across devices (`SaveNode`s): order, day groups, chips and which actions a
// node offers. Pure; the components and the store only draw and call.

import { formatBytes } from './format.ts';
import { playtimeText } from './conflict-logic.ts';
import type { PillTone } from './status';
import type { SaveNode } from './sync-types';

/** Nodes shown before "Show more". */
export const PAGE = 20;

export interface Chip {
  text: string;
  tone: PillTone;
}

export interface NodeView {
  node: SaveNode;
  /** This device's own node, or the name of the device that wrote it. */
  device: string;
  time: string;
  playtime: string | null;
  size: string;
  /** The player's label, else why the node was written. */
  note: string | null;
  chips: Chip[];
  /** Its files must be fetched before it can be restored. */
  needsFetch: boolean;
}

export interface DayGroup {
  key: string;
  label: string;
  items: NodeView[];
}

const REASONS: Record<string, string> = {
  exit: 'After playing',
  manual: 'Snapshot by hand',
  restore: 'Before a restore',
  merge: 'Merge of two devices',
  sync: 'Arrived from sync',
};

/** Why a node was written, in words; an unknown reason is shown as it came. */
export const reasonText = (reason: string | null): string | null =>
  reason === null || reason === '' ? null : (REASONS[reason] ?? reason);

/** Newest first; equal times keep the engine's order. */
export function newestFirst(nodes: readonly SaveNode[]): SaveNode[] {
  return nodes
    .map((node, index) => ({ node, index, at: Date.parse(node.savedAt) || 0 }))
    .sort((a, b) => b.at - a.at || a.index - b.index)
    .map((item) => item.node);
}

export const deviceLabel = (node: SaveNode, thisDeviceId: string | null): string =>
  node.deviceId === thisDeviceId ? 'This device' : node.deviceName?.trim() || 'Another device';

export function chipsOf(node: SaveNode, thisDeviceId: string | null): Chip[] {
  const chips: Chip[] = [];
  if (node.isHead) chips.push({ text: 'Current', tone: 'accent' });
  if (node.conflict) chips.push({ text: 'Conflict', tone: 'warn' });
  if (!node.blobsLocal) {
    // This device's own node whose files are not here: the files live elsewhere, so no device to name.
    const text = node.deviceId === thisDeviceId ? 'Not on this device' : `On ${deviceLabel(node, thisDeviceId)} only`;
    chips.push({ text, tone: 'neutral' });
  }
  return chips;
}

export function nodeView(node: SaveNode, thisDeviceId: string | null): NodeView {
  const at = new Date(node.savedAt);
  return {
    node,
    device: deviceLabel(node, thisDeviceId),
    time: Number.isNaN(at.getTime()) ? node.savedAt : at.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' }),
    playtime: playtimeText(node.playtimeSeconds),
    size: formatBytes(node.sizeBytes),
    note: node.label?.trim() || reasonText(node.reason),
    chips: chipsOf(node, thisDeviceId),
    needsFetch: !node.blobsLocal,
  };
}

const pad = (n: number) => String(n).padStart(2, '0');
const dayKey = (at: Date) => `${at.getFullYear()}-${pad(at.getMonth() + 1)}-${pad(at.getDate())}`;

function dayLabel(at: Date, now: Date): string {
  const days = Math.round(
    (Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()) -
      Date.UTC(at.getFullYear(), at.getMonth(), at.getDate())) / 86_400_000,
  );
  if (days === 0) return 'Today';
  if (days === 1) return 'Yesterday';
  return at.toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });
}

/** The first `limit` nodes, newest first, grouped by local day. */
export function groupByDay(
  nodes: readonly SaveNode[], thisDeviceId: string | null, now: Date, limit = PAGE,
): DayGroup[] {
  const groups: DayGroup[] = [];
  for (const node of newestFirst(nodes).slice(0, limit)) {
    const at = new Date(node.savedAt);
    const valid = !Number.isNaN(at.getTime());
    const key = valid ? dayKey(at) : 'unknown';
    let group = groups.at(-1);
    if (group?.key !== key) {
      group = { key, label: valid ? dayLabel(at, now) : 'Unknown date', items: [] };
      groups.push(group);
    }
    group.items.push(nodeView(node, thisDeviceId));
  }
  return groups;
}

export const hiddenCount = (total: number, limit: number): number => Math.max(0, total - limit);

/** What a node can be asked to do: Restore always; Download only for one that is not here yet. */
export function actionsOf(node: SaveNode): { restore: true; download: boolean } {
  return { restore: true, download: !node.blobsLocal };
}

/** The share of a fetch that is done, 0..1; 0 while the total is unknown. */
export const fetchFraction = (done: number, total: number): number =>
  total > 0 ? Math.min(1, Math.max(0, done / total)) : 0;

/** The name of the device that wrote a snapshot, when it is a device the engine knows. */
export function snapshotDevice(
  devices: readonly { deviceId: string; name: string; isThisDevice: boolean }[],
  deviceId: string | null,
): string | null {
  const found = devices.find((device) => device.deviceId === deviceId);
  return found ? (found.isThisDevice ? 'This device' : found.name) : null;
}
